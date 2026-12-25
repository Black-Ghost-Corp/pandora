//! Pandora: detecta o PC, sugere um modelo, liga o motor e abre o chat.
//!
//! No Windows é um programa sem console: só a janela do chat aparece, e o que
//! precisa ser dito fora dela vai numa caixa de mensagem.

#![cfg_attr(windows, windows_subsystem = "windows")]

mod conversas;
mod gguf;
mod hardware;
mod http;
mod idioma;
mod modelos;
mod motor;
mod plataforma;
mod web;

use idioma::frase;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

/// Segundos sem nenhuma janela até o programa se encerrar.
const SEM_JANELA: u32 = 20;
/// Prazo maior enquanto o navegador abre, o que demora em PCs lentos.
const ABRINDO: u32 = 180;
const SEM_NAVEGADOR: &str = "--sem-navegador";

struct Opcoes {
    raiz: PathBuf,
    navegador: bool,
}

fn main() {
    plataforma::preparar_console();
    idioma::usar(plataforma::idioma());
    // Com --sem-navegador, quem lê é um terminal ou um script.
    let com_janela = !std::env::args().any(|a| a == SEM_NAVEGADOR);
    if com_janela {
        std::panic::set_hook(Box::new(|p| plataforma::avisar(&frase!("A Pandora encontrou um erro e vai fechar.\n\n{p}", "Pandora ran into an error and will close.\n\n{p}"))));
    }
    if let Err(e) = executar() {
        eprintln!("\n  {e}\n");
        if com_janela {
            plataforma::avisar(&e);
        }
        std::process::exit(1);
    }
}

fn opcoes() -> Result<Opcoes, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut o = Opcoes {
        raiz: exe.parent().unwrap_or(Path::new(".")).to_path_buf(),
        navegador: true,
    };
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            // Absoluta: o motor roda a partir da pasta dele.
            "--raiz" => o.raiz = std::path::absolute(args.next().ok_or_else(|| frase!("--raiz precisa de uma pasta", "--raiz needs a folder"))?).map_err(|e| e.to_string())?,
            SEM_NAVEGADOR => o.navegador = false,
            _ => return Err(frase!(
                "Opção desconhecida: {a}\nUse --raiz <pasta> ou --sem-navegador.",
                "Unknown option: {a}\nUse --raiz <folder> or --sem-navegador."
            )),
        }
    }
    Ok(o)
}

fn executar() -> Result<(), String> {
    let o = opcoes()?;
    if !plataforma::unico() {
        return Ok(()); // a outra cópia abre a janela
    }
    let config = web::Config::abrir(&o.raiz);
    let executavel = achar_motor(&o.raiz).ok_or_else(|| {
        frase!(
            "Não encontrei o motor em {}.\nCopie também a pasta \"runtime\", que fica ao lado do Pandora.exe.",
            "Engine not found in {}.\nCopy the \"runtime\" folder too. It must be next to Pandora.exe.",
            o.raiz.join("runtime").display()
        )
    })?;

    println!("\n  Pandora\n");
    let hw = hardware::Hardware::detectar();
    println!("{}", frase!("  Processador  {} ({} threads)", "  Processor    {} ({} threads)", hw.cpu, hw.nucleos));
    println!("{}", frase!("  Memória      {:.0} GB, {:.1} GB livres", "  Memory       {:.0} GB, {:.1} GB free", gib(hw.ram_total).ceil(), gib(hw.ram_livre)));
    for g in &hw.gpus {
        let tipo = if g.dedicada { String::new() } else { frase!(" (integrada)", " (integrated)") };
        println!("{}", frase!("  Vídeo        {}{tipo}, {:.1} GB", "  Graphics     {}{tipo}, {:.1} GB", g.nome, gib(g.vram_total)));
    }
    if hw.gpus.is_empty() {
        println!("{}", frase!("  Vídeo        nenhuma placa compatível; vou usar o processador", "  Graphics     no compatible card; using the processor"));
    }

    let chave = sortear()?;
    let motor = motor::Motor::novo(executavel, o.raiz.join("dados"), sortear()?);
    let servidor = std::net::TcpListener::bind(("127.0.0.1", 0)).map_err(|e| e.to_string())?;
    let porta = servidor.local_addr().map_err(|e| e.to_string())?.port();
    let app = web::App::novo(o.raiz.clone(), config, hw, motor, chave, porta);

    match app.carregar_inicial() {
        Some(nome) => println!("{}", frase!("\n  Carregando   {nome}", "\n  Loading      {nome}")),
        None => println!("{}", frase!(
            "\n  Nenhum modelo na pasta 'modelos'. A janela explica como colocar um.",
            "\n  No model in the 'modelos' folder. The window explains how to add one."
        )),
    }
    if !o.navegador {
        println!("{}", frase!("  Endereço     {}", "  Address      {}", app.url()));
    } else {
        abrir_chat(&app);
    }

    let vigia = app.clone();
    std::thread::spawn(move || {
        // Conta voltas, não horas de relógio: o tempo em repouso não vale.
        let mut restam = ABRINDO;
        loop {
            std::thread::sleep(Duration::from_secs(1));
            if vigia.saindo() {
                return;
            }
            if plataforma::pediram_janela() {
                abrir_chat(&vigia);
                restam = ABRINDO;
            } else if vigia.tem_janela() {
                restam = SEM_JANELA;
            } else if o.navegador || vigia.ja_abriu() {
                restam -= 1;
                if restam == 0 {
                    vigia.encerrar();
                }
            }
        }
    });
    app.servir(servidor);
    Ok(())
}

fn abrir_chat(app: &Arc<web::App>) {
    let url = app.url();
    if !plataforma::abrir_navegador(&url) {
        // Em outra thread: o servidor precisa atender enquanto a caixa está aberta.
        std::thread::spawn(move || {
            plataforma::avisar(&frase!(
                "Não consegui abrir o navegador. Copie este endereço para ele:\n\n{url}",
                "Couldn't open the browser. Copy this address into it:\n\n{url}"
            ))
        });
    }
}

fn achar_motor(raiz: &Path) -> Option<PathBuf> {
    ["runtime/vulkan", "runtime"]
        .iter()
        .map(|p| raiz.join(p).join(plataforma::MOTOR))
        .find(|p| p.is_file())
}

fn gib(b: u64) -> f64 {
    b as f64 / (1u64 << 30) as f64
}

fn sortear() -> Result<String, String> {
    let mut b = [0u8; 24];
    getrandom::fill(&mut b).map_err(|e| e.to_string())?;
    Ok(b.iter().map(|x| format!("{x:02x}")).collect())
}
