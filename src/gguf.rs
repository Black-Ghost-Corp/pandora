//! Lê só o começo de um arquivo GGUF, o suficiente para estimar a memória.
//!
//! A leitura para no vocabulário (`tokenizer.*`), que tem vários MB e deixaria
//! a lista lenta num pendrive USB 2.0. Quem não puder ser lido continua podendo
//! ser executado: aqui nada decide se um modelo roda ou não.

use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufReader, Read};
use std::path::Path;

#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Inteiro(u64),
    Texto(String),
    /// Último número de uma lista por camada: nos Gemma 4 é o das camadas que
    /// crescem com o contexto.
    Lista(Option<u64>),
    Outro,
}

#[derive(Debug, Default)]
pub struct Metadados(HashMap<String, Valor>, u64);

const MAX_CHAVES: u64 = 4096;
const MAX_TEXTO: u64 = 4 << 20;
const MAX_LISTA: u64 = 1 << 20;

impl Metadados {
    pub fn ler(caminho: &Path) -> io::Result<Self> {
        Self::ler_de(BufReader::with_capacity(64 * 1024, File::open(caminho)?))
    }

    pub fn ler_de(mut r: impl Read) -> io::Result<Self> {
        let mut magia = [0u8; 4];
        r.read_exact(&mut magia)?;
        if &magia != b"GGUF" {
            return Err(invalido("não é um arquivo GGUF"));
        }
        if u32_(&mut r)? < 2 {
            return Err(invalido("versão antiga de GGUF"));
        }
        let tensores = u64_(&mut r)?;
        let chaves = u64_(&mut r)?;
        if chaves > MAX_CHAVES {
            return Err(invalido("cabeçalho inválido"));
        }
        let mut mapa = HashMap::new();
        for _ in 0..chaves {
            let chave = texto(&mut r)?;
            if chave.starts_with("tokenizer.") {
                break;
            }
            let tipo = u32_(&mut r)?;
            let valor = valor(&mut r, tipo)?;
            mapa.insert(chave, valor);
        }
        Ok(Metadados(mapa, tensores))
    }

    pub fn texto(&self, chave: &str) -> Option<&str> {
        match self.0.get(chave) {
            Some(Valor::Texto(t)) if !t.is_empty() => Some(t),
            _ => None,
        }
    }

    pub fn arquitetura(&self) -> Option<&str> {
        self.texto("general.architecture")
    }

    /// Chave numérica específica da arquitetura, por exemplo `qwen35.block_count`.
    pub fn numero(&self, sufixo: &str) -> Option<u64> {
        match self.0.get(&format!("{}.{sufixo}", self.arquitetura()?)) {
            Some(Valor::Inteiro(n)) => Some(*n),
            Some(Valor::Lista(n)) => *n,
            _ => None,
        }
    }

    /// Menos tensores do que camadas: é só um pedaço do modelo, como os `mtp-*`.
    pub fn parcial(&self) -> bool {
        self.numero("block_count").is_some_and(|c| self.1 < c)
    }

    /// Bytes que cada token de contexto ocupa no cache de atenção (16 bits).
    pub fn cache_por_token(&self) -> Option<u64> {
        let camadas = self.numero("block_count")?;
        let cabecas = self.numero("attention.head_count")?.max(1);
        let cabecas_kv = self.numero("attention.head_count_kv").unwrap_or(cabecas);
        let por_cabeca = self.numero("embedding_length")? / cabecas;
        let k = self.numero("attention.key_length").unwrap_or(por_cabeca);
        let v = self.numero("attention.value_length").unwrap_or(por_cabeca);
        // Modelos híbridos só guardam cache em 1 de cada N camadas. Nos Gemma, as
        // outras guardam uma janela curta, que não cresce com o contexto.
        let gemma = self.arquitetura().is_some_and(|a| a.starts_with("gemma3") || a.starts_with("gemma4"));
        let intervalo = self.numero("full_attention_interval").unwrap_or(if gemma { 6 } else { 1 }).max(1);
        let total = camadas.div_ceil(intervalo) as u128 * cabecas_kv as u128 * (k as u128 + v as u128) * 2;
        u64::try_from(total).ok()
    }
}

fn invalido(m: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, m)
}

fn u32_(r: &mut impl Read) -> io::Result<u32> {
    let mut b = [0; 4];
    r.read_exact(&mut b)?;
    Ok(u32::from_le_bytes(b))
}

fn u64_(r: &mut impl Read) -> io::Result<u64> {
    let mut b = [0; 8];
    r.read_exact(&mut b)?;
    Ok(u64::from_le_bytes(b))
}

fn texto(r: &mut impl Read) -> io::Result<String> {
    let n = u64_(r)?;
    if n > MAX_TEXTO {
        return Err(invalido("texto grande demais"));
    }
    let mut b = Vec::new();
    r.take(n).read_to_end(&mut b)?;
    if b.len() as u64 != n {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    Ok(String::from_utf8_lossy(&b).into_owned())
}

fn valor(r: &mut impl Read, tipo: u32) -> io::Result<Valor> {
    let largura = match tipo {
        0 | 1 | 7 => 1,
        2 | 3 => 2,
        4..=6 => 4,
        10..=12 => 8,
        8 => return Ok(Valor::Texto(texto(r)?)),
        9 => {
            let dentro = u32_(r)?;
            let n = u64_(r)?;
            if n > MAX_LISTA || dentro == 9 {
                return Err(invalido("lista inválida"));
            }
            let mut ultimo = None;
            for _ in 0..n {
                if let Valor::Inteiro(x) = valor(r, dentro)? {
                    ultimo = Some(x);
                }
            }
            return Ok(Valor::Lista(ultimo));
        }
        _ => return Err(invalido("tipo desconhecido")),
    };
    let mut b = [0u8; 8];
    r.read_exact(&mut b[..largura])?;
    Ok(match tipo {
        0 | 2 | 4 | 10 => Valor::Inteiro(u64::from_le_bytes(b)),
        1 | 3 | 5 | 11 => {
            let desloca = 64 - largura as u32 * 8;
            let n = (i64::from_le_bytes(b) << desloca) >> desloca;
            u64::try_from(n).map_or(Valor::Outro, Valor::Inteiro)
        }
        _ => Valor::Outro,
    })
}

#[cfg(test)]
pub mod testes {
    use super::*;

    pub fn arquivo(pares: &[(&str, Valor)]) -> Vec<u8> {
        let mut b = b"GGUF".to_vec();
        b.extend(3u32.to_le_bytes());
        b.extend(0u64.to_le_bytes());
        b.extend((pares.len() as u64).to_le_bytes());
        let por_texto = |b: &mut Vec<u8>, t: &str| {
            b.extend((t.len() as u64).to_le_bytes());
            b.extend(t.as_bytes());
        };
        for (k, v) in pares {
            por_texto(&mut b, k);
            match v {
                Valor::Texto(t) => {
                    b.extend(8u32.to_le_bytes());
                    por_texto(&mut b, t);
                }
                Valor::Inteiro(n) => {
                    b.extend(4u32.to_le_bytes());
                    b.extend((*n as u32).to_le_bytes());
                }
                _ => unreachable!(),
            }
        }
        b
    }

    #[test]
    fn le_metadados_e_calcula_cache_de_modelo_hibrido() {
        let t = |s: &str| Valor::Texto(s.into());
        let m = Metadados::ler_de(&arquivo(&[
            ("general.architecture", t("qwen35")),
            ("qwen35.block_count", Valor::Inteiro(32)),
            ("qwen35.embedding_length", Valor::Inteiro(2560)),
            ("qwen35.attention.head_count", Valor::Inteiro(16)),
            ("qwen35.attention.head_count_kv", Valor::Inteiro(4)),
            ("qwen35.attention.key_length", Valor::Inteiro(256)),
            ("qwen35.attention.value_length", Valor::Inteiro(256)),
            ("qwen35.full_attention_interval", Valor::Inteiro(4)),
            ("tokenizer.ggml.model", t("gpt2")),
        ])[..])
        .unwrap();
        assert_eq!(m.cache_por_token(), Some(8 * 4 * 512 * 2));
        assert_eq!(m.texto("tokenizer.ggml.model"), None);
    }

    #[test]
    fn cache_do_gemma_nao_conta_as_camadas_de_janela() {
        let m = Metadados::ler_de(&arquivo(&[
            ("general.architecture", Valor::Texto("gemma3".into())),
            ("gemma3.block_count", Valor::Inteiro(48)),
            ("gemma3.embedding_length", Valor::Inteiro(3840)),
            ("gemma3.attention.head_count", Valor::Inteiro(16)),
            ("gemma3.attention.head_count_kv", Valor::Inteiro(8)),
            ("gemma3.attention.key_length", Valor::Inteiro(256)),
            ("gemma3.attention.value_length", Valor::Inteiro(256)),
        ])[..])
        .unwrap();
        assert_eq!(m.cache_por_token(), Some(8 * 8 * 512 * 2));
    }

    #[test]
    fn arquivo_corrompido_da_erro_sem_travar_nem_estourar_memoria() {
        assert!(Metadados::ler_de(&b"PK\x03\x04lixo"[..]).is_err());
        let mut b = b"GGUF".to_vec();
        b.extend(3u32.to_le_bytes());
        b.extend(0u64.to_le_bytes());
        b.extend(1u64.to_le_bytes());
        b.extend(u64::MAX.to_le_bytes()); // chave com tamanho absurdo
        assert!(Metadados::ler_de(&b[..]).is_err());
    }
}
