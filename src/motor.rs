//! Liga, acompanha e troca o llama-server.
//!
//! O motor escuta só em 127.0.0.1, exige uma chave sorteada a cada execução e
//! roda com `--offline`. Se a primeira tentativa falhar, tenta de novo do jeito
//! mais compatível antes de desistir.

use crate::idioma::frase;
use crate::plataforma::{self, Grupo};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Read};
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Fase {
    Parado,
    Carregando,
    Pronto,
    Erro,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Processamento {
    #[default]
    Auto,
    Gpu,
    Cpu,
}

/// Tudo que é preciso para carregar um modelo.
#[derive(Clone, Debug)]
pub struct Pedido {
    pub id: String,
    pub nome: String,
    pub arquivo: PathBuf,
    pub tamanho: u64,
    pub contexto: u64,
    pub processamento: Processamento,
    /// Opções extras do llama-server, para quem quiser ir além da interface.
    pub extras: Vec<String>,
    /// Há placa dedicada? Sem ela, o automático usa a CPU.
    pub tem_gpu: bool,
    /// Não cabe na memória livre: lê do disco sob demanda.
    pub excede: bool,
}

#[derive(Serialize, Clone, Debug)]
pub struct Estado {
    pub fase: Fase,
    pub id: Option<String>,
    pub nome: Option<String>,
    pub contexto: u64,
    pub progresso: f32,
    pub segundos: f32,
    /// Camadas na placa e total, como o motor informou.
    pub camadas: Option<(u32, u32)>,
    /// A primeira tentativa falhou e o modelo está rodando no modo compatível.
    pub compativel: bool,
    pub detalhe: Option<String>,
}

pub struct Motor {
    executavel: PathBuf,
    dados: PathBuf,
    chave: String,
    grupo: Grupo,
    estado: Mutex<(u64, Estado)>,
    mudou: Condvar,
    filho: Mutex<Option<Child>>,
    porta: AtomicU64,
    geracao: AtomicU64,
    registro: Mutex<VecDeque<String>>,
}

enum Fim {
    Pronto,
    Trocado,
    Falhou,
}

fn travar<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Motor {
    pub fn novo(executavel: PathBuf, dados: PathBuf, chave: String) -> Arc<Self> {
        Arc::new(Motor {
            executavel,
            dados,
            chave,
            grupo: Grupo::novo(),
            estado: Mutex::new((
                1,
                Estado {
                    fase: Fase::Parado,
                    id: None,
                    nome: None,
                    contexto: 0,
                    progresso: 0.0,
                    segundos: 0.0,
                    camadas: None,
                    compativel: false,
                    detalhe: None,
                },
            )),
            mudou: Condvar::new(),
            filho: Mutex::new(None),
            porta: AtomicU64::new(0),
            geracao: AtomicU64::new(0),
            registro: Mutex::new(VecDeque::new()),
        })
    }

    pub fn estado(&self) -> (u64, Estado) {
        travar(&self.estado).clone()
    }

    /// Espera o estado passar da versão `vista`, ou o prazo acabar.
    pub fn esperar(&self, vista: u64, prazo: Duration) -> Option<(u64, Estado)> {
        let g = travar(&self.estado);
        let (g, r) = self
            .mudou
            .wait_timeout_while(g, prazo, |e| e.0 == vista)
            .unwrap_or_else(|e| e.into_inner());
        (!r.timed_out()).then(|| g.clone())
    }

    fn mudar(&self, f: impl FnOnce(&mut Estado)) {
        let mut g = travar(&self.estado);
        f(&mut g.1);
        g.0 += 1;
        self.mudou.notify_all();
    }

    pub fn registro(&self) -> Vec<String> {
        travar(&self.registro).iter().cloned().collect()
    }

    /// Endereço e chave para falar com o motor, se ele estiver pronto.
    pub fn acesso(&self) -> Option<(String, &str)> {
        (self.estado().1.fase == Fase::Pronto)
            .then(|| (format!("http://127.0.0.1:{}", self.porta.load(Ordering::SeqCst)), self.chave.as_str()))
    }

    /// Muda a cada carregamento pedido.
    pub fn geracao(&self) -> u64 {
        self.geracao.load(Ordering::SeqCst)
    }

    pub fn parar(&self) {
        self.geracao.fetch_add(1, Ordering::SeqCst);
        self.matar();
    }

    /// Fecha o modelo atual e já mostra o próximo como carregando.
    pub fn esvaziar(&self, id: String, nome: String) {
        self.mudar(|e| {
            e.fase = Fase::Carregando;
            e.id = Some(id);
            e.nome = Some(nome);
            e.progresso = 0.0;
            e.segundos = 0.0;
        });
        self.parar();
    }

    fn matar(&self) {
        if let Some(mut f) = travar(&self.filho).take() {
            let _ = f.kill();
            let _ = f.wait();
        }
    }

    pub fn carregar(self: &Arc<Self>, p: Pedido) {
        let minha = self.geracao.fetch_add(1, Ordering::SeqCst) + 1;
        self.mudar(|e| {
            *e = Estado {
                fase: Fase::Carregando,
                id: Some(p.id.clone()),
                nome: Some(p.nome.clone()),
                contexto: p.contexto,
                progresso: 0.0,
                segundos: 0.0,
                camadas: None,
                compativel: false,
                detalhe: None,
            }
        });
        let eu = Arc::clone(self);
        std::thread::spawn(move || {
            eu.matar();
            let mut fim = eu.tentar(&p, false, minha);
            if matches!(fim, Fim::Falhou) {
                eu.mudar_se(minha, |e| {
                    e.compativel = true;
                    e.progresso = 0.0;
                    e.camadas = None;
                });
                fim = eu.tentar(&p, true, minha);
            }
            if matches!(fim, Fim::Falhou) {
                let detalhe = eu.motivo();
                eu.mudar_se(minha, |e| {
                    e.fase = Fase::Erro;
                    e.detalhe = Some(detalhe);
                });
            }
        });
    }

    fn mudar_se(&self, geracao: u64, f: impl FnOnce(&mut Estado)) {
        if self.geracao.load(Ordering::SeqCst) == geracao {
            self.mudar(f);
        }
    }

    fn argumentos(&self, p: &Pedido, compativel: bool, porta: u16) -> Vec<String> {
        let mut a: Vec<String> = Vec::new();
        let mut por = |itens: &[&str]| a.extend(itens.iter().map(|s| s.to_string()));
        por(&["-m", &p.arquivo.to_string_lossy()]);
        por(&["-c", &p.contexto.to_string(), "-np", "1"]);
        let so_cpu = compativel
            || match p.processamento {
                Processamento::Cpu => true,
                Processamento::Gpu => false,
                // GPU integrada Intel mediu ~4x mais lenta que a CPU do mesmo PC.
                Processamento::Auto => !p.tem_gpu,
            };
        if so_cpu {
            por(&["--device", "none"]);
        }
        // Ler tudo para a memória evita depender do pendrive depois de carregado.
        por(&["--load-mode", if compativel || p.excede { "mmap" } else { "none" }]);
        // Por padrão ele guarda até 8 GB de conversas anteriores na RAM.
        por(&["--cache-ram", "512"]);
        // Lê a pergunta em partes menores, para "Parar" valer logo em PCs lentos.
        por(&["-b", "512"]);
        // Nível em que o motor informa as camadas na placa. Conferido: ele não
        // registra o texto da conversa.
        por(&["-lv", "4", "--no-log-prefix", "--no-log-timestamps"]);
        a.extend(p.extras.iter().cloned());
        // Por último, para valerem sobre qualquer opção extra.
        a.extend(
            ["--host", "127.0.0.1", "--port", &porta.to_string(), "--offline", "--no-ui", "--cors-origins", "localhost"]
                .map(String::from),
        );
        a
    }

    fn tentar(self: &Arc<Self>, p: &Pedido, compativel: bool, minha: u64) -> Fim {
        let inicio = Instant::now();
        travar(&self.registro).clear();
        let porta = match TcpListener::bind(("127.0.0.1", 0)).and_then(|l| l.local_addr()) {
            Ok(a) => a.port(),
            Err(_) => return Fim::Falhou,
        };
        let temporarios = self.dados.join("tmp");
        let _ = std::fs::create_dir_all(&temporarios);

        let mut cmd = Command::new(&self.executavel);
        // Quem já usa o llama.cpp pode ter opções dele nas variáveis do Windows. Elas
        // mudariam o motor sem a pessoa pedir, até para abrir acesso remoto.
        for (nome, _) in std::env::vars_os() {
            if nome.to_string_lossy().to_uppercase().starts_with("LLAMA_") {
                cmd.env_remove(nome);
            }
        }
        cmd.args(self.argumentos(p, compativel, porta))
            .current_dir(self.executavel.parent().unwrap_or(&self.dados))
            .env("LLAMA_API_KEY", &self.chave)
            // Se o motor quiser gravar algo, que seja no pendrive e não no PC.
            .env("LLAMA_CACHE", &temporarios)
            .env("APPDATA", &temporarios)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        plataforma::sem_janela(&mut cmd);
        {
            let mut vaga = travar(&self.filho);
            if self.geracao.load(Ordering::SeqCst) != minha {
                return Fim::Trocado;
            }
            let mut filho = match cmd.spawn() {
                Ok(f) => f,
                Err(e) => {
                    self.anotar(frase!("não foi possível iniciar o motor: {e}", "could not start the engine: {e}"));
                    return Fim::Falhou;
                }
            };
            self.grupo.incluir(&filho);
            if let Some(s) = filho.stdout.take() {
                self.escutar(s, minha);
            }
            if let Some(s) = filho.stderr.take() {
                self.escutar(s, minha);
            }
            *vaga = Some(filho);
        }
        self.porta.store(porta as u64, Ordering::SeqCst);

        let cliente = crate::web::cliente(Some(Duration::from_secs(2)));
        let saude = format!("http://127.0.0.1:{porta}/health");
        loop {
            std::thread::sleep(Duration::from_millis(150));
            let lidos = {
                let mut vaga = travar(&self.filho);
                if self.geracao.load(Ordering::SeqCst) != minha {
                    return Fim::Trocado;
                }
                let Some(f) = vaga.as_mut() else { return Fim::Falhou };
                if !matches!(f.try_wait(), Ok(None)) {
                    return Fim::Falhou;
                }
                plataforma::bytes_lidos(f)
            };
            let pronto = cliente.get(&saude).call().is_ok_and(|r| r.status() == 200);
            let segundos = inicio.elapsed().as_secs_f32();
            // O motor diz "offloaded 25/25" até quando só usa a CPU; o que conta
            // é ter reservado memória numa placa.
            let na_placa = pronto && travar(&self.registro).iter().any(|l| usa_placa(l));
            self.mudar_se(minha, |e| {
                e.segundos = segundos;
                e.progresso = if pronto {
                    1.0
                } else {
                    // Guarda o fim da barra para o preparo depois da leitura.
                    (lidos as f32 / p.tamanho.max(1) as f32).min(1.0) * 0.95
                };
                if pronto {
                    e.fase = Fase::Pronto;
                    if !na_placa {
                        e.camadas = e.camadas.map(|(_, total)| (0, total));
                    }
                }
            });
            if pronto {
                self.vigiar(minha);
                return Fim::Pronto;
            }
        }
    }

    /// Avisa a interface se o motor cair depois de pronto. O progresso fica em 1,
    /// e é assim que ela sabe que o modelo chegou a abrir.
    fn vigiar(self: &Arc<Self>, minha: u64) {
        let eu = Arc::clone(self);
        std::thread::spawn(move || loop {
            std::thread::sleep(Duration::from_millis(500));
            let caiu = {
                let mut vaga = travar(&eu.filho);
                if eu.geracao.load(Ordering::SeqCst) != minha {
                    return;
                }
                !matches!(vaga.as_mut().map(|f| f.try_wait()), Some(Ok(None)))
            };
            if caiu {
                let detalhe = eu.motivo();
                eu.mudar_se(minha, |e| {
                    e.fase = Fase::Erro;
                    e.detalhe = Some(detalhe);
                });
                return;
            }
        });
    }

    fn escutar(self: &Arc<Self>, saida: impl Read + Send + 'static, minha: u64) {
        let eu = Arc::clone(self);
        std::thread::spawn(move || {
            let mut leitor = BufReader::new(saida);
            let mut linha = Vec::new();
            while matches!(leitor.read_until(b'\n', &mut linha), Ok(n) if n > 0) {
                let texto = String::from_utf8_lossy(&linha).trim_end().to_string();
                linha.clear();
                if let Some(c) = camadas(&texto) {
                    eu.mudar_se(minha, |e| e.camadas = Some(c));
                }
                if eu.geracao.load(Ordering::SeqCst) == minha {
                    eu.anotar(texto);
                }
            }
        });
    }

    fn anotar(&self, linha: String) {
        let mut r = travar(&self.registro);
        if r.len() >= 1000 {
            r.pop_front();
        }
        r.push_back(linha);
    }

    /// A primeira linha de erro costuma ser a causa; as seguintes, consequência.
    fn motivo(&self) -> String {
        let r = travar(&self.registro);
        r.iter()
            .find(|l| {
                let l = l.to_ascii_lowercase();
                l.contains("error") || l.contains("failed")
            })
            .or_else(|| r.back())
            .cloned()
            .unwrap_or_else(|| frase!("o motor fechou sem informar o motivo", "the engine closed without giving a reason"))
    }
}

/// Reconhece `Vulkan0 model buffer size = 1211.05 MiB`.
fn usa_placa(linha: &str) -> bool {
    linha.contains("model buffer size") && !linha.contains("CPU")
}

/// Lê `offloaded 33/33 layers to GPU`.
fn camadas(linha: &str) -> Option<(u32, u32)> {
    let resto = linha.split("offloaded ").nth(1)?;
    let (a, b) = resto.split_once(" layers")?.0.split_once('/')?;
    Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
}

#[cfg(test)]
mod testes {
    use super::*;

    fn pedido(proc_: Processamento, tem_gpu: bool) -> Pedido {
        Pedido {
            id: "m".into(),
            nome: "m".into(),
            arquivo: "m.gguf".into(),
            tamanho: 1,
            contexto: 4096,
            processamento: proc_,
            extras: vec!["--host".into(), "0.0.0.0".into()],
            tem_gpu,
            excede: false,
        }
    }

    fn args(p: &Pedido, compativel: bool) -> String {
        Motor::novo("x".into(), "y".into(), "k".into()).argumentos(p, compativel, 9).join(" ")
    }

    #[test]
    fn opcoes_extras_nao_abrem_o_motor_para_a_rede() {
        let a = args(&pedido(Processamento::Auto, true), false);
        assert!(a.rfind("--host 127.0.0.1") > a.rfind("--host 0.0.0.0"), "{a}");
        assert!(a.contains("--offline"));
    }

    #[test]
    fn automatico_so_usa_placa_dedicada_mas_a_escolha_do_usuario_vence() {
        assert!(!args(&pedido(Processamento::Auto, true), false).contains("--device none"));
        assert!(args(&pedido(Processamento::Auto, false), false).contains("--device none"));
        assert!(!args(&pedido(Processamento::Gpu, false), false).contains("--device none"));
        assert!(args(&pedido(Processamento::Gpu, true), true).contains("--device none"));
    }

    #[test]
    fn reconhece_memoria_reservada_na_placa() {
        assert!(usa_placa("load_tensors:      Vulkan0 model buffer size =  1211.05 MiB"));
        assert!(!usa_placa("load_tensors:   CPU_Mapped model buffer size =   397.85 MiB"));
    }

    #[test]
    fn entende_camadas_na_placa() {
        assert_eq!(camadas("load_tensors: offloaded 20/33 layers to GPU"), Some((20, 33)));
        assert_eq!(camadas("outra linha"), None);
    }
}
