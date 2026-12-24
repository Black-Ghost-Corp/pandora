//! Encontra modelos, estima como cada um roda neste PC e sugere um.
//!
//! Tudo aqui é informativo. Nenhuma função devolve "proibido": um modelo grande
//! demais recebe o aviso `Excede` e continua podendo ser carregado.

use crate::gguf::Metadados;
use crate::hardware::Hardware;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

const GB: f64 = 1e9;
/// Folga que o motor deixa livre na placa, mais os buffers de cálculo.
const RESERVA_VRAM: f64 = 1.45 * GB;
const RESERVA_RAM: f64 = 0.8 * GB;
/// Abaixo disso a resposta sai mais devagar do que dá gosto de ler.
const RITMO_CONFORTAVEL: f64 = 15.0;
/// Banda efetiva da RAM, medida com llama-bench (DDR5, i7-13650HX).
const BANDA_RAM: f64 = 38.0 * GB;

#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Onde {
    /// Inteiro na placa de vídeo.
    Gpu,
    /// Parte na placa, parte na RAM.
    Dividido,
    /// Só processador e RAM.
    Ram,
    /// Maior que a memória livre: roda lendo do disco, bem devagar.
    Excede,
}

#[derive(Serialize, Clone, Copy, Debug)]
pub struct Ajuste {
    pub onde: Onde,
    pub na_gpu: u64,
    pub na_ram: u64,
    pub sobra: u64,
    /// Estimativa grosseira; a interface mostra só a faixa, não o número.
    pub tokens_s: f64,
}

#[derive(Serialize, Clone, Debug)]
pub struct Modelo {
    /// Caminho relativo a `modelos/`, ou absoluto se estiver fora do pendrive.
    pub id: String,
    pub nome: String,
    pub tamanho: u64,
    pub parametros_b: f64,
    pub ativos_b: f64,
    pub contexto_max: u64,
    pub contexto: u64,
    pub licenca: Option<String>,
    pub externo: bool,
    /// `false` para modelos de busca/embedding, que não conversam.
    pub conversa: bool,
    /// `false` se falta uma parte, se o cabeçalho não pôde ser lido ou se é um
    /// auxiliar. Continua podendo ser carregado, só não é sugerido.
    pub completo: bool,
    pub ajuste: Ajuste,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ItemCatalogo {
    pub nome: String,
    pub arquivo: String,
    pub tamanho: u64,
    pub parametros_b: f64,
    #[serde(default)]
    pub ativos_b: Option<f64>,
    pub licenca: String,
    pub pagina: String,
    #[serde(default, skip_deserializing)]
    pub ajuste: Option<Ajuste>,
}

impl Ajuste {
    /// Responde num ritmo bom de ler?
    pub fn confortavel(&self) -> bool {
        self.tokens_s
            >= match self.onde {
                Onde::Excede => f64::INFINITY,
                // A estimativa dividida ainda não foi conferida em medição limpa
                // e depende muito da RAM do PC: pede folga.
                Onde::Dividido => RITMO_CONFORTAVEL * 1.5,
                _ => RITMO_CONFORTAVEL,
            }
    }
}

/// Banda de memória efetiva típica por tamanho de placa. O ponto de 6 GB foi
/// medido (RTX 3050 Laptop); os demais são valores conservadores.
fn banda_gpu(vram_total: f64) -> f64 {
    GB * match vram_total / GB {
        v if v < 5.0 => 80.0,
        v if v < 7.5 => 115.0,
        v if v < 11.0 => 200.0,
        v if v < 15.0 => 280.0,
        v if v < 20.0 => 350.0,
        _ => 600.0,
    }
}

/// `ativos` é a fração dos pesos lida a cada token (menor que 1 em modelos MoE).
pub fn avaliar(pesos: u64, cache: u64, ativos: f64, hw: &Hardware) -> Ajuste {
    let total = pesos as f64 + cache as f64;
    let vram: f64 = hw
        .dedicadas()
        .map(|g| (g.vram_livre as f64 - RESERVA_VRAM).max(0.0))
        .sum();
    let ram = (hw.ram_livre as f64 - RESERVA_RAM).max(0.0);

    // Encostar menos de meio GB de um modelo na placa não compensa.
    let na_gpu = match total.min(vram) {
        g if g < 0.5 * GB && g < total => 0.0,
        g => g,
    };
    let resto = total - na_gpu;
    let na_ram = resto.min(ram);
    let sobra = resto - na_ram;

    let maior = hw.dedicadas().map(|g| g.vram_total as f64).fold(0.0, f64::max);
    let segundos = (na_gpu / banda_gpu(maior) + na_ram / BANDA_RAM) * ativos.clamp(0.02, 1.0)
        + sobra / (0.1 * GB); // o que não cabe é relido do disco

    Ajuste {
        onde: if sobra > 0.0 {
            Onde::Excede
        } else if na_ram == 0.0 {
            Onde::Gpu
        } else if na_gpu > 0.0 {
            Onde::Dividido
        } else {
            Onde::Ram
        },
        na_gpu: na_gpu as u64,
        na_ram: na_ram as u64,
        sobra: sobra as u64,
        tokens_s: if segundos > 0.0 { 1.0 / segundos } else { 0.0 },
    }
}

/// O maior modelo que ainda responde num ritmo confortável; se nenhum
/// responder, o mais rápido.
pub fn sugerir<'a, T>(
    itens: &'a [T],
    ver: impl Fn(&'a T) -> Option<(f64, u64, Ajuste)>,
) -> Option<&'a T> {
    let vistos: Vec<_> = itens.iter().filter_map(|i| Some((i, ver(i)?))).collect();
    let confortaveis = vistos
        .iter()
        .filter(|(_, (_, _, a))| a.confortavel())
        .max_by(|(_, a), (_, b)| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    confortaveis
        .or_else(|| {
            vistos
                .iter()
                .max_by(|(_, a), (_, b)| a.2.tokens_s.total_cmp(&b.2.tokens_s))
        })
        .map(|(i, _)| *i)
}

pub fn sugerir_instalado(modelos: &[Modelo]) -> Option<&Modelo> {
    sugerir(modelos, |m| (m.conversa && m.completo).then_some((m.parametros_b, m.tamanho, m.ajuste)))
}

/// Só indica baixar o que cabe no disco onde o launcher está.
pub fn sugerir_catalogo(itens: &[ItemCatalogo], capacidade: u64) -> Option<&ItemCatalogo> {
    let limite = (capacidade as f64 * 0.95) as u64;
    sugerir(itens, |i| (i.tamanho <= limite).then_some((i.parametros_b, i.tamanho, i.ajuste?)))
}

pub fn catalogo(raiz: &Path, hw: &Hardware) -> Vec<ItemCatalogo> {
    const EMBUTIDO: &str = include_str!("../catalogo.json");
    let mut itens: Vec<ItemCatalogo> = std::fs::read_to_string(raiz.join("catalogo.json"))
        .ok()
        .and_then(|t| serde_json::from_str(t.trim_start_matches('\u{feff}')).ok())
        .unwrap_or_else(|| serde_json::from_str(EMBUTIDO).expect("catálogo embutido válido"));
    for i in &mut itens {
        let ativos = i.ativos_b.map_or(1.0, |a| a / i.parametros_b);
        i.ajuste = Some(avaliar(i.tamanho, 400_000_000, ativos, hw));
    }
    itens
}

pub fn listar(raiz: &Path, externos: &[String], hw: &Hardware) -> Vec<Modelo> {
    let pasta = raiz.join("modelos");
    let mut arquivos = Vec::new();
    procurar(&pasta, 0, &mut arquivos);
    let mut lista: Vec<Modelo> = arquivos
        .iter()
        .filter_map(|p| {
            let id = p.strip_prefix(&pasta).ok()?.to_string_lossy().replace('\\', "/");
            descrever(p, id, false, hw)
        })
        .collect();
    lista.extend(
        externos
            .iter()
            .filter_map(|p| descrever(Path::new(p), p.clone(), true, hw)),
    );
    lista.sort_by(|a, b| b.parametros_b.total_cmp(&a.parametros_b).then(a.nome.cmp(&b.nome)));
    lista
}

fn procurar(pasta: &Path, nivel: u8, achados: &mut Vec<PathBuf>) {
    let Ok(itens) = std::fs::read_dir(pasta) else { return };
    for item in itens.flatten() {
        // O macOS cria um "._nome" ao lado de cada arquivo copiado para exFAT.
        if item.file_name().to_string_lossy().starts_with("._") {
            continue;
        }
        let p = item.path();
        if p.is_dir() {
            if nivel < 4 {
                procurar(&p, nivel + 1, achados);
            }
        } else if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("gguf")) {
            achados.push(p);
        }
    }
}

/// `None` só para o que não é modelo: projetor de imagem, adaptador, ou a
/// segunda parte em diante de um modelo dividido em vários arquivos.
pub fn descrever(caminho: &Path, id: String, externo: bool, hw: &Hardware) -> Option<Modelo> {
    let base = caminho.file_stem()?.to_string_lossy().into_owned();
    let (base, partes) = match dividido(&base) {
        Some((nome, 1, total)) => (nome.to_string(), total),
        Some(_) => return None,
        None => (base, 1),
    };
    let (tamanho, todas) = tamanho_total(caminho, partes)?;
    let lido = Metadados::ler(caminho);
    let mut completo = todas && lido.is_ok();
    let meta = lido.unwrap_or_default();
    let arq = meta.arquitetura().unwrap_or("");
    if arq == "clip"
        || base.to_ascii_lowercase().contains("mmproj")
        || matches!(meta.texto("general.type"), Some("mmproj" | "adapter" | "imatrix"))
    {
        return None;
    }

    let (parametros_b, mut ativos_b) = meta
        .texto("general.size_label")
        .and_then(rotulo)
        .or_else(|| rotulo(&base))
        .unwrap_or_else(|| {
            let b = tamanho as f64 / GB / 0.62;
            (b, b)
        });
    // Em rótulos como `64x994M` as partes têm muito em comum, e a conta exagera.
    // Menos de 1 bit por parâmetro não existe: aí vale o tamanho do arquivo.
    let parametros_b = if ativos_b < parametros_b && (tamanho as f64) < parametros_b * GB / 8.0 && tamanho > 100_000_000 {
        tamanho as f64 / GB / 0.62
    } else {
        parametros_b
    };
    ativos_b = ativos_b.min(parametros_b);
    // MoE sem a parte ativa no nome, como o gpt-oss. A folga cobre as camadas
    // que todos os tokens usam.
    if let (Some(total @ 1..), Some(usados @ 1..)) = (meta.numero("expert_count"), meta.numero("expert_used_count")) {
        if ativos_b == parametros_b {
            ativos_b *= (1.5 * usados as f64 / total as f64).min(1.0);
        }
    }
    completo &= !arq.ends_with("assistant") && (partes > 1 || !meta.parcial());
    let nome = base.to_ascii_lowercase();
    let busca = arq.contains("bert")
        || arq.contains("embedding")
        || arq == "t5encoder"
        || meta.numero("pooling_type").unwrap_or(0) > 0
        || nome.contains("embedding")
        || nome.contains("rerank");
    let contexto_max = meta.numero("context_length").unwrap_or(0);
    let limite = |padrao: u64| if contexto_max > 0 { padrao.min(contexto_max) } else { padrao };
    // Sem metadados, supõe um cache parecido com o de um modelo denso comum.
    let por_token = meta
        .cache_por_token()
        .unwrap_or((parametros_b * 30_000.0) as u64)
        .min(1 << 24);
    let medir = |ctx: u64| avaliar(tamanho, por_token * ctx, ativos_b / parametros_b, hw);

    let mut contexto = limite(16_384);
    let mut ajuste = medir(contexto);
    if matches!(ajuste.onde, Onde::Ram | Onde::Excede) {
        contexto = limite(8_192);
        ajuste = medir(contexto);
    }

    Some(Modelo {
        id,
        nome: base,
        tamanho,
        parametros_b,
        ativos_b,
        contexto_max,
        contexto,
        licenca: meta.texto("general.license").map(Into::into),
        externo,
        conversa: !busca,
        completo,
        ajuste,
    })
}

/// `modelo-00001-of-00003` → `("modelo", 1, 3)`
fn dividido(base: &str) -> Option<(&str, u32, u32)> {
    let (inicio, total) = base.rsplit_once("-of-")?;
    let (nome, parte) = inicio.rsplit_once('-')?;
    if parte.len() != 5 || total.len() != 5 {
        return None;
    }
    Some((nome, parte.parse().ok()?, total.parse().ok()?))
}

fn tamanho_total(caminho: &Path, partes: u32) -> Option<(u64, bool)> {
    let primeiro = std::fs::metadata(caminho).ok()?.len();
    if partes <= 1 {
        return Some((primeiro, true));
    }
    let nome = caminho.file_name()?.to_string_lossy().into_owned();
    let resto: Vec<u64> = (2..=partes)
        .filter_map(|n| {
            let outro = nome.replacen("-00001-of-", &format!("-{n:05}-of-"), 1);
            Some(std::fs::metadata(caminho.with_file_name(outro)).ok()?.len())
        })
        .collect();
    Some((primeiro + resto.iter().sum::<u64>(), resto.len() + 1 == partes as usize))
}

/// Bilhões de parâmetros (total, ativos por token) a partir de rótulos como
/// `4B`, `E4B`, `270M`, `35B-A3B` e `8x7B`.
fn rotulo(texto: &str) -> Option<(f64, f64)> {
    fn numero(p: &str) -> Option<f64> {
        let escala = match p.chars().last()?.to_ascii_uppercase() {
            'T' => 1000.0,
            'B' => 1.0,
            'M' => 0.001,
            _ => return None,
        };
        let n: f64 = p[..p.len() - 1].parse().ok()?;
        (n > 0.0 && n.is_finite()).then_some(n * escala)
    }
    let mut total = None;
    let mut ativos = None;
    for p in texto.split(['-', '_', ' ']).filter(|p| p.is_ascii() && p.len() > 1) {
        if let Some((n, cada)) = p.split_once(['x', 'X']) {
            if let (Ok(n), Some(cada)) = (n.parse::<f64>(), numero(cada)) {
                total = total.or(Some(n * cada));
                ativos = ativos.or(Some(cada * n.min(2.0)));
                continue;
            }
        }
        match p.as_bytes()[0] {
            b'A' | b'a' => ativos = ativos.or(numero(&p[1..])),
            b'E' | b'e' => total = total.or(numero(&p[1..])),
            _ => total = total.or(numero(p)),
        }
    }
    let total = total?;
    Some((total, ativos.unwrap_or(total).min(total)))
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::hardware::Gpu;

    fn pc(ram_livre: f64, vram: Option<f64>) -> Hardware {
        Hardware {
            id: "teste".into(),
            cpu: "cpu".into(),
            nucleos: 8,
            ram_total: (ram_livre * 1.4 * GB) as u64,
            ram_livre: (ram_livre * GB) as u64,
            gpus: vram
                .map(|v| Gpu {
                    nome: "gpu".into(),
                    dedicada: true,
                    vram_total: (v * GB) as u64,
                    vram_livre: (v * 0.9 * GB) as u64,
                })
                .into_iter()
                .collect(),
        }
    }

    fn sugestao_em(hw: &Hardware, disco_gb: f64) -> String {
        let c = catalogo(Path::new("nao-existe"), hw);
        sugerir_catalogo(&c, (disco_gb * GB) as u64).unwrap().nome.clone()
    }

    fn sugestao(hw: &Hardware) -> String {
        sugestao_em(hw, 64.0)
    }

    #[test]
    fn sugestao_acompanha_o_hardware() {
        assert_eq!(sugestao(&pc(5.0, None)), "Qwen3.5 2B");
        assert_eq!(sugestao(&pc(10.0, Some(6.4))), "Qwen3.5 4B");
        assert_eq!(sugestao(&pc(10.0, Some(8.6))), "Qwen3.5 9B");
        // MoE lê só parte dos pesos por token, então dividir com a RAM compensa.
        assert_eq!(sugestao(&pc(20.0, Some(12.9))), "Gemma 4 26B MoE");
        assert_eq!(sugestao(&pc(4.0, Some(12.9))), "Gemma 4 12B");
        assert_eq!(sugestao(&pc(20.0, Some(25.7))), "Qwen3.8 27B");
    }

    #[test]
    fn nao_indica_baixar_o_que_nao_cabe_no_pendrive() {
        assert_eq!(sugestao_em(&pc(20.0, Some(25.7)), 15.5), "Gemma 4 12B");
    }

    #[test]
    fn pc_muito_fraco_ainda_recebe_sugestao() {
        assert_eq!(sugestao(&pc(0.5, None)), "Qwen3.5 0.8B");
    }

    #[test]
    fn gpu_integrada_nao_conta_como_vram() {
        let mut hw = pc(10.0, Some(8.0));
        hw.gpus[0].dedicada = false;
        assert_eq!(avaliar(2_700_000_000, 0, 1.0, &hw).onde, Onde::Ram);
    }

    #[test]
    fn classifica_onde_o_modelo_fica() {
        let hw = pc(10.0, Some(6.4));
        assert_eq!(avaliar(2_740_000_000, 268_000_000, 1.0, &hw).onde, Onde::Gpu);
        assert_eq!(avaliar(5_680_000_000, 268_000_000, 1.0, &hw).onde, Onde::Dividido);
        assert_eq!(avaliar(40_000_000_000, 0, 1.0, &hw).onde, Onde::Excede);
    }

    #[test]
    fn entende_rotulos_de_tamanho() {
        assert_eq!(rotulo("4B"), Some((4.0, 4.0)));
        assert_eq!(rotulo("E4B"), Some((4.0, 4.0)));
        assert_eq!(rotulo("35B-A3B"), Some((35.0, 3.0)));
        assert_eq!(rotulo("8x7B"), Some((56.0, 14.0)));
        assert_eq!(rotulo("270M"), Some((0.27, 0.27)));
        assert_eq!(rotulo("Mistral-Small-24B-Q4_K_M"), Some((24.0, 24.0)));
        assert_eq!(rotulo("modelo-sem-rotulo"), None);
    }

    #[test]
    fn modelo_em_partes_aparece_uma_vez_com_o_tamanho_somado() {
        let raiz = std::env::temp_dir().join(format!("pandora-{}", std::process::id()));
        let dir = raiz.join("modelos/sub");
        std::fs::create_dir_all(&dir).unwrap();
        for n in 1..=3 {
            std::fs::write(dir.join(format!("x-7B-{n:05}-of-00003.gguf")), [0u8; 100]).unwrap();
        }
        std::fs::write(dir.join("mmproj-F16.gguf"), [0u8; 10]).unwrap();
        std::fs::write(dir.join("._x-7B.gguf"), [0u8; 10]).unwrap();
        let l = listar(&raiz, &[], &pc(10.0, None));
        std::fs::remove_dir_all(&raiz).unwrap();
        assert_eq!(l.len(), 1, "{l:?}");
        assert_eq!((l[0].id.as_str(), l[0].tamanho), ("sub/x-7B-00001-of-00003.gguf", 300));
    }

    #[test]
    fn modelo_incompleto_aparece_mas_nao_e_sugerido() {
        use crate::gguf::{testes::arquivo, Valor};
        let raiz = std::env::temp_dir().join(format!("pandora-incompleto-{}", std::process::id()));
        let dir = raiz.join("modelos");
        std::fs::create_dir_all(&dir).unwrap();
        let com = |arq: &str, camadas: u64| {
            arquivo(&[("general.architecture", Valor::Texto(arq.into())), (&format!("{arq}.block_count"), Valor::Inteiro(camadas))])
        };
        std::fs::write(dir.join("bom-1B.gguf"), com("qwen35", 0)).unwrap();
        std::fs::write(dir.join("vazio-9B.gguf"), "").unwrap();
        std::fs::write(dir.join("mtp-Qwen3.8-27B-Q4_0.gguf"), com("qwen35", 65)).unwrap();
        std::fs::write(dir.join("mtp-gemma-4-26B.gguf"), com("gemma4-assistant", 0)).unwrap();
        std::fs::write(dir.join("grande-70B-00001-of-00003.gguf"), com("llama", 0)).unwrap();
        let l = listar(&raiz, &[], &pc(10.0, Some(8.6)));
        std::fs::remove_dir_all(&raiz).unwrap();
        assert_eq!(l.len(), 5);
        assert_eq!(l.iter().filter(|m| m.completo).count(), 1);
        assert_eq!(sugerir_instalado(&l).unwrap().nome, "bom-1B");
    }

    #[test]
    fn reconhece_moe_sem_rotulo_e_modelo_de_busca() {
        use crate::gguf::{testes::arquivo, Valor};
        let raiz = std::env::temp_dir().join(format!("pandora-meta-{}", std::process::id()));
        std::fs::create_dir_all(&raiz).unwrap();
        let ler = |nome: &str, arq: &str, extras: &[(&str, u64)]| {
            let chaves: Vec<String> = extras.iter().map(|(k, _)| format!("{arq}.{k}")).collect();
            let mut pares = vec![("general.architecture", Valor::Texto(arq.into()))];
            pares.extend(chaves.iter().zip(extras).map(|(k, (_, v))| (k.as_str(), Valor::Inteiro(*v))));
            let p = raiz.join(nome);
            std::fs::write(&p, arquivo(&pares)).unwrap();
            descrever(&p, nome.into(), false, &pc(10.0, None)).unwrap()
        };
        let moe = ler("gpt-oss-20b.gguf", "gpt-oss", &[("expert_count", 32), ("expert_used_count", 4)]);
        let busca = ler("Qwen3-8B.gguf", "qwen3", &[("pooling_type", 3)]);
        let comum = ler("Qwen3-4B.gguf", "qwen3", &[]);
        std::fs::remove_dir_all(&raiz).unwrap();
        assert_eq!((moe.parametros_b, moe.ativos_b), (20.0, 3.75));
        assert!(moe.conversa && !busca.conversa && comum.conversa);
        assert_eq!(comum.ativos_b, comum.parametros_b);
    }
}
