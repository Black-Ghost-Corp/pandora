//! Servidor local da interface. Só atende em 127.0.0.1.
//!
//! Três barreiras impedem que um site aberto no navegador converse com a IA:
//! o cabeçalho `Host` precisa ser o nosso, toda chamada leva uma chave sorteada
//! a cada execução, e a página não pode buscar nada fora dela mesma (CSP).

use crate::conversas::{self, Conversa, Conversas};
use crate::hardware::Hardware;
use crate::http::{self, Pedido};
use crate::idioma::{self, frase};
use crate::modelos::{self, Modelo, Onde};
use crate::motor::{Fase, Motor, Processamento};
use crate::plataforma;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::BTreeMap;
use std::io::{self, Read};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const CSP: &str = "default-src 'none'; script-src 'self'; style-src 'self'; font-src 'self'; img-src 'self' data:; \
                   connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'";
const MAX_CORPO: u64 = 64 << 20;

/// Cliente para falar com o motor. Ignora proxies do sistema: a conversa nunca
/// pode passar por outro computador.
pub fn cliente(prazo: Option<Duration>) -> ureq::Agent {
    ureq::Agent::config_builder()
        .proxy(None)
        .http_status_as_error(false)
        .timeout_global(prazo)
        .build()
        .new_agent()
}

/// O que o usuário escolheu, guardado no pendrive e separado por computador.
#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct Config {
    escolhas: BTreeMap<String, Escolha>,
    externos: Vec<String>,
    /// `pt` ou `en`, só depois de escolhido na tela.
    idioma: Option<String>,
}

impl Config {
    /// Lê o que está salvo e já passa a falar a língua escolhida.
    pub fn abrir(raiz: &Path) -> Self {
        let config: Config = std::fs::read_to_string(raiz.join("dados/config.json"))
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default();
        config.idioma.as_deref().map(idioma::usar);
        config
    }
}

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Escolha {
    modelo: String,
    contexto: Option<u64>,
    processamento: Processamento,
    extras: String,
}

pub struct App {
    raiz: PathBuf,
    hw: Mutex<Hardware>,
    motor: Arc<Motor>,
    conversas: Conversas,
    config: Mutex<Config>,
    chave: String,
    porta: u16,
    janelas: AtomicUsize,
    ja_abriu: AtomicBool,
    saindo: AtomicBool,
}

impl App {
    pub fn novo(raiz: PathBuf, config: Config, hw: Hardware, motor: Arc<Motor>, chave: String, porta: u16) -> Arc<Self> {
        Arc::new(App {
            conversas: Conversas::novo(raiz.join("dados/conversas")),
            raiz,
            hw: Mutex::new(hw),
            motor,
            config: Mutex::new(config),
            chave,
            porta,
            janelas: AtomicUsize::new(0),
            ja_abriu: AtomicBool::new(false),
            saindo: AtomicBool::new(false),
        })
    }

    pub fn url(&self) -> String {
        // Depois do '#', a chave não sai do navegador nem aparece em registros.
        format!("http://127.0.0.1:{}/#{}", self.porta, self.chave)
    }

    pub fn tem_janela(&self) -> bool {
        self.janelas.load(Ordering::SeqCst) > 0
    }

    /// A pessoa clicou em Encerrar: não é mais hora de abrir janelas.
    pub fn saindo(&self) -> bool {
        self.saindo.load(Ordering::SeqCst)
    }

    pub fn ja_abriu(&self) -> bool {
        self.ja_abriu.load(Ordering::SeqCst)
    }

    fn hw(&self) -> Hardware {
        self.hw.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    /// Mede de novo a memória livre. O identificador fica: as escolhas salvas
    /// dependem dele.
    fn medir(&self) {
        let novo = Hardware::detectar();
        let mut hw = self.hw.lock().unwrap_or_else(|e| e.into_inner());
        *hw = Hardware { id: std::mem::take(&mut hw.id), ..novo };
    }

    fn config(&self) -> std::sync::MutexGuard<'_, Config> {
        self.config.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn modelos(&self) -> Vec<Modelo> {
        let externos = self.config().externos.clone();
        modelos::listar(&self.raiz, &externos, &self.hw())
    }

    /// Ao abrir: a última escolha feita neste PC, senão a sugestão.
    pub fn carregar_inicial(&self) -> Option<String> {
        let lista = self.modelos();
        let salva = self.config().escolhas.get(&self.hw().id).cloned();
        let escolha = match salva {
            Some(e) if lista.iter().any(|m| m.id == e.modelo) => e,
            _ => Escolha {
                modelo: modelos::sugerir_instalado(&lista)?.id.clone(),
                ..Default::default()
            },
        };
        self.carregar(&escolha).ok()
    }

    /// Nunca recusa por tamanho ou hardware: só falha se o arquivo não existir.
    fn carregar(&self, e: &Escolha) -> Result<String, String> {
        let caminho = Path::new(&e.modelo);
        let externo = caminho.is_absolute();
        let arquivo = if externo { caminho.to_path_buf() } else { self.raiz.join("modelos").join(caminho) };
        if !arquivo.is_file() {
            return Err(frase!("arquivo não encontrado", "file not found"));
        }
        let descrever = || {
            let mut hw = self.hw();
            if e.processamento == Processamento::Cpu {
                hw.gpus.clear(); // a placa não vai ajudar, então não entra na conta
            }
            let tem_gpu = hw.dedicadas().next().is_some();
            modelos::descrever(&arquivo, e.modelo.clone(), externo, &hw).map(|m| (m, tem_gpu))
        };
        let recusa = || frase!("este arquivo é parte de outro modelo, não um modelo completo", "this file is part of another model, not a complete one");
        let (mut m, mut tem_gpu) = descrever().ok_or_else(recusa)?;
        if self.motor.estado().1.fase != Fase::Parado {
            // O modelo anterior ainda ocupa memória: fecha antes de medir de novo.
            self.motor.esvaziar(m.id, m.nome);
            self.medir();
            (m, tem_gpu) = descrever().ok_or_else(recusa)?;
        }
        self.motor.carregar(crate::motor::Pedido {
            id: m.id,
            nome: m.nome.clone(),
            arquivo,
            tamanho: m.tamanho,
            contexto: e.contexto.filter(|c| *c > 0).unwrap_or(m.contexto),
            processamento: e.processamento,
            extras: separar(&e.extras),
            tem_gpu,
            excede: m.ajuste.onde == Onde::Excede,
        });
        Ok(m.nome)
    }

    /// Carrega e, só se o modelo abrir, guarda como a escolha deste PC. Assim
    /// um arquivo corrompido não volta a falhar na próxima abertura.
    fn escolher(self: &Arc<Self>, mut e: Escolha) -> Result<(), String> {
        if let Some(id) = interno(&self.raiz.join("modelos"), &e.modelo) {
            e.modelo = id;
        }
        self.carregar(&e)?;
        let minha = self.motor.geracao();
        let app = Arc::clone(self);
        std::thread::spawn(move || {
            let mut vista = 0;
            loop {
                let Some((v, estado)) = app.motor.esperar(vista, Duration::from_secs(60)) else { continue };
                vista = v;
                if app.motor.geracao() != minha || estado.fase == Fase::Erro {
                    return;
                }
                if estado.fase == Fase::Pronto {
                    return app.guardar(e);
                }
            }
        });
        Ok(())
    }

    /// Fecha o motor e sai, sem cortar uma gravação no meio.
    pub fn encerrar(&self) -> ! {
        self.motor.parar();
        let _vez = self.conversas.esperar_vez();
        let _config = self.config();
        std::process::exit(0)
    }

    fn guardar(&self, e: Escolha) {
        let mut c = self.config();
        if Path::new(&e.modelo).is_absolute() && !c.externos.contains(&e.modelo) {
            c.externos.push(e.modelo.clone());
        }
        c.escolhas.insert(self.hw().id, e);
        self.gravar(&c);
    }

    /// Pendrive protegido contra gravação não impede o uso.
    fn gravar(&self, c: &Config) {
        let _ = std::fs::create_dir_all(self.raiz.join("dados"));
        if let Ok(t) = serde_json::to_vec_pretty(c) {
            let _ = conversas::gravar(&self.raiz.join("dados/config.json"), &t);
        }
    }

    fn inventario(&self) -> serde_json::Value {
        // Com um modelo aberto, a memória dele contaria como ocupada por outros.
        if !matches!(self.motor.estado().1.fase, Fase::Carregando | Fase::Pronto) {
            self.medir();
        }
        let hw = self.hw();
        let lista = self.modelos();
        let catalogo = modelos::catalogo(&self.raiz, &hw);
        let disco = plataforma::disco(&self.raiz);
        let sugerido = modelos::sugerir_instalado(&lista);
        // FAT32 não guarda arquivos de 4 GB ou mais.
        let maior = if disco.formato == "FAT32" { disco.total.min(u32::MAX as u64) } else { disco.total };
        // Só indica baixar outro quando ele for um passo acima do que já existe,
        // ou quando nada do que existe responde bem neste computador.
        let baixar = modelos::sugerir_catalogo(&catalogo, maior).filter(|c| {
            sugerido.is_none_or(|m| {
                c.parametros_b > m.parametros_b * 1.2 || (!m.ajuste.confortavel() && c.ajuste.is_some_and(|a| a.confortavel()))
            })
        });
        json!({
            "hardware": hw,
            "disco": disco,
            "pasta": self.raiz.join("modelos"),
            "modelos": lista,
            "sugerido": sugerido.map(|m| &m.id),
            "baixar": baixar,
            "catalogo": catalogo,
            "escolha": self.config().escolhas.get(&hw.id),
        })
    }

    pub fn servir(self: &Arc<Self>, porta: TcpListener) {
        let app = Arc::clone(self);
        http::servir(porta, move |p| app.atender(p));
    }

    fn atender(self: &Arc<Self>, mut p: Pedido) -> io::Result<()> {
        if p.cabecalho("Host") != Some(&format!("127.0.0.1:{}", self.porta)) {
            return p.responder(403, &[], b"");
        }
        let caminho = p.caminho.clone();
        if !caminho.starts_with("/api/") {
            let pagina;
            let (corpo, tipo): (&[u8], &str) = match caminho.as_str() {
                "/" => {
                    let inicio = format!("<html data-idioma=\"{}\"", idioma::atual());
                    pagina = include_str!("../ui/index.html").replacen("<html", &inicio, 1);
                    (pagina.as_bytes(), "text/html; charset=utf-8")
                }
                "/idioma.js" => (include_bytes!("../ui/idioma.js"), "text/javascript; charset=utf-8"),
                "/app.js" => (include_bytes!("../ui/app.js"), "text/javascript; charset=utf-8"),
                "/markdown.js" => (include_bytes!("../ui/markdown.js"), "text/javascript; charset=utf-8"),
                "/app.css" => (include_bytes!("../ui/app.css"), "text/css; charset=utf-8"),
                "/fonts/plex-sans-400.woff2" => (include_bytes!("../ui/fonts/plex-sans-400.woff2"), "font/woff2"),
                "/fonts/plex-sans-500.woff2" => (include_bytes!("../ui/fonts/plex-sans-500.woff2"), "font/woff2"),
                "/fonts/plex-sans-600.woff2" => (include_bytes!("../ui/fonts/plex-sans-600.woff2"), "font/woff2"),
                "/fonts/plex-mono-400.woff2" => (include_bytes!("../ui/fonts/plex-mono-400.woff2"), "font/woff2"),
                "/fonts/plex-mono-500.woff2" => (include_bytes!("../ui/fonts/plex-mono-500.woff2"), "font/woff2"),
                "/fonts/plex-mono-600.woff2" => (include_bytes!("../ui/fonts/plex-mono-600.woff2"), "font/woff2"),
                _ => return p.responder(404, &[], b""),
            };
            return p.responder(
                200,
                &[("Content-Type", tipo), ("Content-Security-Policy", CSP), ("Referrer-Policy", "no-referrer")],
                corpo,
            );
        }
        if p.cabecalho("X-Chave") != Some(&self.chave) {
            return p.responder(401, &[], b"");
        }

        // Sem isto, a pasta que sumiu pareceria uma lista vazia de conversas.
        if caminho.starts_with("/api/conversas") && !self.raiz.is_dir() {
            return responder(p, 507, &json!({ "erro": frase!("o pendrive foi desconectado", "the USB stick was disconnected") }));
        }

        let Some(corpo) = p.corpo(MAX_CORPO)? else {
            return responder(p, 413, &json!({ "erro": frase!("a conversa é grande demais", "the chat is too large") }));
        };
        match (p.metodo.as_str(), caminho.as_str()) {
            ("GET", "/api/eventos") => self.eventos(p),
            ("GET", "/api/inventario") => responder(p, 200, &self.inventario()),
            ("GET", "/api/registro") => responder(p, 200, &json!(self.motor.registro())),
            ("POST", "/api/carregar") => {
                let feito = serde_json::from_slice::<Escolha>(&corpo)
                    .map_err(|e| e.to_string())
                    .and_then(|e| self.escolher(e));
                match feito {
                    Ok(()) => responder(p, 200, &json!({})),
                    Err(erro) => responder(p, 400, &json!({ "erro": erro })),
                }
            }
            ("POST", "/api/idioma") => match serde_json::from_slice::<String>(&corpo) {
                Ok(codigo) if idioma::usar(&codigo) => {
                    let mut c = self.config();
                    c.idioma = Some(codigo);
                    self.gravar(&c);
                    drop(c);
                    responder(p, 200, &json!({}))
                }
                _ => p.responder(400, &[], b""),
            },
            ("POST", "/api/abrir-pasta") => {
                let pasta = self.raiz.join("modelos");
                let _ = std::fs::create_dir_all(&pasta);
                plataforma::abrir_pasta(&pasta);
                responder(p, 200, &json!({}))
            }
            ("POST", "/api/conversa") => self.conversa(p, &corpo),
            ("GET", "/api/conversas") => devolver(p, self.conversas.listar()),
            ("POST", c) if c.starts_with("/api/conversas/") => {
                let d = match serde_json::from_slice::<Guardada>(&corpo) {
                    Ok(d) => d,
                    Err(e) => return responder(p, 400, &json!({ "erro": e.to_string() })),
                };
                let id = d.id.as_deref().unwrap_or("");
                match c {
                    "/api/conversas/ler" => devolver(p, self.conversas.ler(id)),
                    "/api/conversas/renomear" => devolver(p, self.conversas.renomear(id, &d.conversa.titulo)),
                    "/api/conversas/apagar" => devolver(p, self.conversas.apagar(id)),
                    "/api/conversas/salvar" => devolver(p, self.conversas.salvar(d.id, d.conversa)),
                    _ => p.responder(404, &[], b""),
                }
            }
            ("POST", "/api/encerrar") => {
                self.saindo.store(true, Ordering::SeqCst);
                let _ = responder(p, 200, &json!({})); // encerra mesmo se a janela já se foi
                self.encerrar();
            }
            _ => p.responder(404, &[], b""),
        }
    }

    /// Fica aberto enquanto a janela existir; é assim que o launcher sabe que
    /// pode encerrar quando ela fecha.
    fn eventos(&self, p: Pedido) -> io::Result<()> {
        struct Aberta<'a>(&'a AtomicUsize);
        impl Drop for Aberta<'_> {
            fn drop(&mut self) {
                self.0.fetch_sub(1, Ordering::SeqCst);
            }
        }
        self.janelas.fetch_add(1, Ordering::SeqCst);
        self.ja_abriu.store(true, Ordering::SeqCst);
        let _aberta = Aberta(&self.janelas);

        let mut saida = p.fluxo(200, "application/x-ndjson")?;
        let mut vista = 0;
        loop {
            match self.motor.esperar(vista, Duration::from_secs(3)) {
                Some((v, estado)) => {
                    vista = v;
                    let mut linha = serde_json::to_vec(&estado)?;
                    linha.push(b'\n');
                    saida.enviar(&linha)?;
                }
                None => saida.enviar(b"\n")?,
            }
        }
    }

    fn conversa(&self, p: Pedido, corpo: &[u8]) -> io::Result<()> {
        let Some((base, chave)) = self.motor.acesso() else {
            return responder(p, 503, &json!({ "erro": frase!("o modelo ainda não está pronto", "the model is not ready yet") }));
        };
        let resposta = cliente(None)
            .post(format!("{base}/v1/chat/completions"))
            .header("Authorization", format!("Bearer {chave}"))
            .header("Content-Type", "application/json")
            .send(corpo);
        let resposta = match resposta {
            Ok(x) => x,
            Err(e) => return responder(p, 502, &json!({ "erro": e.to_string() })),
        };
        let mut saida = p.fluxo(resposta.status().as_u16(), "text/event-stream")?;
        let mut leitor = resposta.into_body().into_reader();
        let mut bloco = [0u8; 8192];
        // Se a janela fechar ou o usuário parar, `enviar` falha, a conexão com o
        // motor cai junto e ele interrompe a geração.
        loop {
            match leitor.read(&mut bloco) {
                // Se o motor cair no meio, a página recebe o fim e guarda o que chegou.
                Ok(0) | Err(_) => return saida.fechar(),
                Ok(n) => saida.enviar(&bloco[..n])?,
            }
        }
    }
}

/// O caminho colado é de um arquivo que já está na pasta de modelos? Então vale
/// o nome de lá, que não muda com a letra da unidade.
fn interno(pasta: &Path, modelo: &str) -> Option<String> {
    let caminho = Path::new(modelo);
    if !caminho.is_absolute() {
        return None;
    }
    let dentro = caminho.canonicalize().ok()?;
    let resto = dentro.strip_prefix(pasta.canonicalize().ok()?).ok()?;
    Some(resto.to_string_lossy().replace('\\', "/"))
}

/// Separa as opções por espaços, respeitando aspas. A barra invertida é comum,
/// porque aparece nos caminhos do Windows.
fn separar(texto: &str) -> Vec<String> {
    let mut partes = Vec::new();
    let mut atual: Option<String> = None;
    let mut aspas = None;
    for c in texto.chars() {
        match (aspas, c) {
            (Some(a), _) if a == c => aspas = None,
            (None, '"' | '\'') => {
                aspas = Some(c);
                atual.get_or_insert_default();
            }
            (None, _) if c.is_whitespace() => partes.extend(atual.take()),
            _ => atual.get_or_insert_default().push(c),
        }
    }
    partes.extend(atual);
    partes
}

#[derive(Deserialize)]
struct Guardada {
    id: Option<String>,
    #[serde(flatten)]
    conversa: Conversa,
}

fn devolver<T: Serialize>(p: Pedido, feito: io::Result<T>) -> io::Result<()> {
    match feito {
        Ok(v) => responder(p, 200, &json!(v)),
        Err(e) => {
            let (status, erro) = match e.kind() {
                io::ErrorKind::NotFound => (404, frase!("a conversa não existe mais", "the chat no longer exists")),
                _ if conversas::danificado(&e) => (422, frase!("o arquivo desta conversa está danificado", "this chat's file is damaged")),
                io::ErrorKind::PermissionDenied | io::ErrorKind::ReadOnlyFilesystem => {
                    (507, frase!("o disco não aceita gravação", "the disk is write-protected"))
                }
                io::ErrorKind::StorageFull => (507, frase!("o disco está cheio", "the disk is full")),
                _ => (507, e.to_string()),
            };
            responder(p, status, &json!({ "erro": erro }))
        }
    }
}

fn responder(p: Pedido, status: u16, corpo: &serde_json::Value) -> io::Result<()> {
    p.responder(status, &[("Content-Type", "application/json; charset=utf-8")], corpo.to_string().as_bytes())
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::io::Write;
    use std::net::TcpStream;

    fn no_ar() -> u16 {
        let porta = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let n = porta.local_addr().unwrap().port();
        let hw = Hardware { id: "x".into(), cpu: "x".into(), nucleos: 1, ram_total: 0, ram_livre: 0, gpus: vec![] };
        let app = App::novo("nao-existe".into(), Config::default(), hw, Motor::novo("x".into(), "x".into(), "k".into()), "certa".into(), n);
        std::thread::spawn(move || app.servir(porta));
        n
    }

    /// Envia o texto e devolve o que veio.
    fn pedir(porta: u16, texto: &str) -> String {
        let mut c = TcpStream::connect(("127.0.0.1", porta)).unwrap();
        c.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        c.write_all(texto.replace("PORTA", &porta.to_string()).as_bytes()).unwrap();
        let mut r = Vec::new();
        let _ = c.read_to_end(&mut r);
        String::from_utf8_lossy(&r).into_owned()
    }

    #[test]
    fn so_atende_a_propria_pagina_com_a_chave() {
        let n = no_ar();
        let pagina = pedir(n, "GET / HTTP/1.1\r\nHost: 127.0.0.1:PORTA\r\n\r\n");
        assert!(pagina.starts_with("HTTP/1.1 200") && pagina.contains("default-src 'none'") && pagina.ends_with("</html>\n"));
        assert!(pedir(n, "GET / HTTP/1.1\r\nHost: mal.example\r\n\r\n").starts_with("HTTP/1.1 403"));
        let api = "GET /api/registro HTTP/1.1\r\nHost: 127.0.0.1:PORTA\r\n";
        assert!(pedir(n, &format!("{api}\r\n")).starts_with("HTTP/1.1 401"));
        assert!(pedir(n, &format!("{api}x-chave: certa\r\n\r\n")).ends_with("[]"));
    }

    #[test]
    fn conexoes_paradas_e_pedidos_malformados_nao_prendem_ninguem() {
        let n = no_ar();
        let _paradas: Vec<_> = (0..20).map(|_| TcpStream::connect(("127.0.0.1", n)).unwrap()).collect();
        let post = "POST /api/carregar HTTP/1.1\r\nHost: 127.0.0.1:PORTA\r\nX-Chave: certa\r\nContent-Length: ";
        assert!(pedir(n, &format!("{post}100000000000\r\n\r\n")).starts_with("HTTP/1.1 413"));
        assert!(pedir(n, &format!("{post}18446744073709551616\r\n\r\n")).is_empty());
        for lixo in ["\r\n\r\n", "GET /\r\n\r\n", "\u{0}\u{1}\n", "GET / HTTP/1.1\r\nsem dois pontos\r\n\r\n"] {
            assert!(pedir(n, lixo).is_empty(), "{lixo:?}");
        }
        assert!(pedir(n, &format!("GET / HTTP/1.1\r\nX: {}\r\n\r\n", "a".repeat(40 << 10))).is_empty());
        assert!(pedir(n, &format!("{post}2\r\n\r\n{{}}")).starts_with("HTTP/1.1 400"));
    }

    #[test]
    fn caminho_colado_de_dentro_da_pasta_vira_o_nome_de_la() {
        let raiz = std::env::temp_dir().join(format!("pandora-é interno-{}", std::process::id()));
        std::fs::create_dir_all(raiz.join("sub")).unwrap();
        std::fs::write(raiz.join("sub/a.gguf"), "x").unwrap();
        let dentro = interno(&raiz, &raiz.join("sub").join("a.gguf").to_string_lossy());
        let fora = interno(&raiz.join("sub"), &raiz.to_string_lossy());
        std::fs::remove_dir_all(&raiz).unwrap();
        assert_eq!((dentro.as_deref(), fora), (Some("sub/a.gguf"), None));
        assert_eq!(interno(&raiz, "sub/a.gguf"), None);
    }

    #[test]
    fn opcoes_extras_respeitam_aspas_e_barras() {
        assert_eq!(separar("  -ngl 20\t--mlock "), ["-ngl", "20", "--mlock"]);
        assert_eq!(separar(r#"--lora "C:\Meus modelos\a.gguf" -t 4"#), ["--lora", r"C:\Meus modelos\a.gguf", "-t", "4"]);
        assert_eq!(separar(r#"--kw '{"a": "b c"}' """#), ["--kw", r#"{"a": "b c"}"#, ""]);
        assert!(separar("   ").is_empty());
    }
}
