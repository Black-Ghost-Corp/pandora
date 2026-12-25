//! Conversas guardadas no pendrive, um arquivo JSON legível para cada uma.

use crate::idioma::frase;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Mensagem {
    pub role: String,
    pub content: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Conversa {
    pub titulo: String,
    /// Milissegundos desde 1970.
    pub alterada: u64,
    pub modelo: Option<String>,
    pub mensagens: Vec<Mensagem>,
}

#[derive(Deserialize)]
struct Resumo {
    titulo: String,
    alterada: u64,
}

#[derive(Serialize, Debug)]
pub struct Item {
    pub id: String,
    /// `None` quando o arquivo está danificado; ele aparece para poder ser apagado.
    pub titulo: Option<String>,
    pub alterada: u64,
}

/// O que a janela precisa mandar de volta na próxima gravação.
#[derive(Serialize, Debug)]
pub struct Salva {
    pub id: String,
    pub alterada: u64,
}

pub struct Conversas {
    pasta: PathBuf,
    /// Uma alteração por vez, mesmo com duas janelas abertas.
    vez: Mutex<()>,
}

impl Conversas {
    pub fn novo(pasta: PathBuf) -> Self {
        Conversas { pasta, vez: Mutex::new(()) }
    }

    /// Quem segura a vez impede novas gravações; ao encerrar, garante que a
    /// última terminou.
    pub fn esperar_vez(&self) -> MutexGuard<'_, ()> {
        self.vez.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Só aceita os nomes que nós mesmos geramos, então não há como sair da pasta.
    fn caminho(&self, id: &str) -> io::Result<PathBuf> {
        if id.len() != 32 || !id.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
            return Err(io::ErrorKind::NotFound.into());
        }
        Ok(self.pasta.join(format!("{id}.json")))
    }

    /// Mais recentes primeiro.
    pub fn listar(&self) -> io::Result<Vec<Item>> {
        let itens = match fs::read_dir(&self.pasta) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            outro => outro?,
        };
        let _vez = self.esperar_vez();
        let ids: BTreeSet<String> = itens
            .flatten()
            .filter_map(|i| {
                let nome = i.file_name().into_string().ok()?;
                let id = match nome.strip_suffix(".tmp") {
                    Some(id) => self.recuperar(id)?,
                    None => nome.strip_suffix(".json")?,
                };
                self.caminho(id).is_ok().then(|| id.to_string())
            })
            .collect();
        let mut lista: Vec<Item> = ids
            .into_iter()
            .filter_map(|id| {
                let (titulo, alterada) = match ler_json::<Resumo>(&self.caminho(&id).ok()?) {
                    Ok(r) => (Some(r.titulo), r.alterada),
                    Err(e) if danificado(&e) => (None, 0),
                    // Ocupado por outro programa, por exemplo: não é motivo para apagar.
                    Err(_) => (Some(frase!("Não consegui ler agora", "Chat unavailable right now")), 0),
                };
                Some(Item { id, titulo, alterada })
            })
            .collect();
        lista.sort_by_key(|i| std::cmp::Reverse(i.alterada));
        Ok(lista)
    }

    pub fn ler(&self, id: &str) -> io::Result<Conversa> {
        ler_json(&self.caminho(id)?)
    }

    /// Uma gravação cortada bem no fim deixa a conversa inteira num `.tmp`.
    fn recuperar<'a>(&self, id: &'a str) -> Option<&'a str> {
        let destino = self.caminho(id).ok()?;
        let tmp = destino.with_extension("tmp");
        if destino.exists() || ler_json::<Resumo>(&tmp).is_err() {
            return None;
        }
        fs::rename(tmp, destino).ok().map(|_| id)
    }

    /// Sem `id`, cria uma conversa nova. `c.alterada` diz que versão a janela
    /// conhecia: se o disco tem outra, guarda à parte em vez de passar por cima.
    pub fn salvar(&self, id: Option<String>, mut c: Conversa) -> io::Result<Salva> {
        let _vez = self.esperar_vez();
        let conhecida = match id {
            None => None,
            Some(id) => match ler_json::<Resumo>(&self.caminho(&id)?) {
                Ok(r) => (r.alterada == c.alterada).then_some(id),
                Err(e) if e.kind() == io::ErrorKind::NotFound => None,
                Err(e) if danificado(&e) => Some(id),
                Err(e) => return Err(e),
            },
        };
        let id = match conhecida {
            Some(id) => id,
            None => {
                let mut b = [0u8; 16];
                getrandom::fill(&mut b).map_err(io::Error::other)?;
                b.iter().map(|x| format!("{x:02x}")).collect()
            }
        };
        let destino = self.caminho(&id)?;
        c.titulo = limitar(&c.titulo);
        c.alterada = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_millis() as u64);
        fs::create_dir_all(&self.pasta)?;
        gravar(&destino, &serde_json::to_vec_pretty(&c)?)?;
        Ok(Salva { id, alterada: c.alterada })
    }

    /// Muda só o título. A data fica, para a conversa não pular de lugar na lista.
    pub fn renomear(&self, id: &str, titulo: &str) -> io::Result<()> {
        let _vez = self.esperar_vez();
        let mut c = self.ler(id)?;
        c.titulo = limitar(titulo);
        gravar(&self.caminho(id)?, &serde_json::to_vec_pretty(&c)?)
    }

    pub fn apagar(&self, id: &str) -> io::Result<()> {
        let _vez = self.esperar_vez();
        let caminho = self.caminho(id)?;
        let _ = fs::remove_file(caminho.with_extension("tmp"));
        fs::remove_file(caminho)
    }
}

/// O arquivo foi lido, mas o conteúdo não serve.
pub fn danificado(e: &io::Error) -> bool {
    matches!(e.kind(), io::ErrorKind::InvalidData | io::ErrorKind::UnexpectedEof)
}

fn limitar(titulo: &str) -> String {
    titulo.trim().chars().take(120).collect()
}

fn ler_json<T: serde::de::DeserializeOwned>(caminho: &Path) -> io::Result<T> {
    Ok(serde_json::from_slice(&fs::read(caminho)?)?)
}

/// Grava ao lado e só então substitui: arrancar o pendrive no meio não estraga
/// a versão anterior.
pub fn gravar(destino: &Path, dados: &[u8]) -> io::Result<()> {
    let tmp = destino.with_extension("tmp");
    let feito = (|| {
        let mut f = File::create(&tmp)?;
        f.write_all(dados)?;
        f.sync_all()?;
        drop(f);
        fs::rename(&tmp, destino)
    })();
    if feito.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    feito
}

#[cfg(test)]
mod testes {
    use super::*;

    struct Pasta(PathBuf);
    impl Drop for Pasta {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn novo(nome: &str) -> (Pasta, Conversas) {
        let p = std::env::temp_dir().join(format!("ia-conversas-{nome}-{}", std::process::id()));
        (Pasta(p.clone()), Conversas::novo(p))
    }

    fn conversa(t: &str) -> Conversa {
        Conversa {
            titulo: t.into(),
            mensagens: vec![Mensagem { role: "user".into(), content: t.into() }],
            ..Default::default()
        }
    }

    #[test]
    fn salva_atualiza_lista_e_apaga() {
        let (_p, c) = novo("basico");
        assert!(c.listar().unwrap().is_empty());
        let Salva { id: a, alterada } = c.salvar(None, conversa("primeira é 🌎")).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(5));
        let b = c.salvar(None, conversa("segunda")).unwrap().id;
        assert_eq!(c.listar().unwrap()[0].id, b);
        std::thread::sleep(std::time::Duration::from_millis(5));
        let editada = Conversa { alterada, ..conversa("primeira, editada") };
        assert_eq!(c.salvar(Some(a.clone()), editada).unwrap().id, a);

        let l = c.listar().unwrap();
        assert_eq!((l.len(), l[0].titulo.as_deref()), (2, Some("primeira, editada")));
        assert_eq!(c.ler(&a).unwrap().mensagens, conversa("primeira, editada").mensagens);
        c.apagar(&a).unwrap();
        assert!(c.ler(&a).is_err());
        assert_eq!(c.listar().unwrap().len(), 1);
    }

    #[test]
    fn renomear_mantem_mensagens_e_data() {
        let (_p, c) = novo("renomear");
        let id = c.salvar(None, conversa("antigo")).unwrap().id;
        let antes = c.ler(&id).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(5));
        c.renomear(&id, "  novo título ").unwrap();
        let depois = c.ler(&id).unwrap();
        assert_eq!(depois, Conversa { titulo: "novo título".into(), ..antes });
        assert!(c.renomear(&"0".repeat(32), "x").is_err());
    }

    #[test]
    fn arquivo_danificado_aparece_e_pode_ser_apagado() {
        let (p, c) = novo("dano");
        let id = c.salvar(None, conversa("x")).unwrap().id;
        fs::write(p.0.join(format!("{id}.json")), "{\"titulo\": \"cort").unwrap();
        fs::write(p.0.join("anotacao.json"), "{}").unwrap(); // não é nosso
        let l = c.listar().unwrap();
        assert_eq!((l.len(), &l[0].titulo), (1, &None));
        assert!(c.ler(&id).is_err());
        c.apagar(&id).unwrap();
        assert!(p.0.join("anotacao.json").exists());
    }

    #[test]
    fn janela_desatualizada_nao_apaga_o_que_a_outra_escreveu() {
        let (_p, c) = novo("janelas");
        let v1 = c.salvar(None, conversa("início")).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(5));
        let da_b = Conversa { alterada: v1.alterada, ..conversa("janela B") };
        assert_eq!(c.salvar(Some(v1.id.clone()), da_b).unwrap().id, v1.id);

        let da_a = Conversa { alterada: v1.alterada, ..conversa("janela A") };
        let copia = c.salvar(Some(v1.id.clone()), da_a.clone()).unwrap().id;
        assert_ne!(copia, v1.id);
        assert_eq!(c.ler(&v1.id).unwrap().titulo, "janela B");
        c.apagar(&v1.id).unwrap();
        assert_ne!(c.salvar(Some(v1.id.clone()), da_a).unwrap().id, v1.id);
    }

    #[test]
    fn gravacao_cortada_no_fim_volta_para_a_lista() {
        let (p, c) = novo("cortada");
        let id = c.salvar(None, conversa("x")).unwrap().id;
        let (json, tmp) = (p.0.join(format!("{id}.json")), p.0.join(format!("{id}.tmp")));
        fs::rename(&json, &tmp).unwrap();
        assert_eq!(c.listar().unwrap()[0].titulo.as_deref(), Some("x"));
        assert!(json.exists() && !tmp.exists());
        fs::write(&tmp, "resto").unwrap();
        c.apagar(&id).unwrap();
        assert!(!tmp.exists() && c.listar().unwrap().is_empty());
    }

    #[test]
    fn identificador_nao_sai_da_pasta() {
        let (_p, c) = novo("caminho");
        for id in ["../../IA", "..\\config", "", "C:\\x", &"A".repeat(32), &"a".repeat(33)] {
            assert!(c.ler(id).is_err() && c.apagar(id).is_err(), "{id}");
            assert!(c.salvar(Some(id.into()), conversa("x")).is_err(), "{id}");
        }
    }
}
