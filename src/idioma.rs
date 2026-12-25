//! Português ou inglês: o que foi escolhido na tela ou, sem escolha, a língua do
//! Windows. As frases da página ficam em `ui/idioma.js`.

use std::sync::atomic::{AtomicBool, Ordering};

static INGLES: AtomicBool = AtomicBool::new(false);

/// Aceita `pt` ou `en`. Qualquer outro valor não muda nada e devolve `false`.
pub fn usar(codigo: &str) -> bool {
    let ingles = match codigo {
        "pt" => false,
        "en" => true,
        _ => return false,
    };
    INGLES.store(ingles, Ordering::Relaxed);
    true
}

pub fn atual() -> &'static str {
    if INGLES.load(Ordering::Relaxed) { "en" } else { "pt" }
}

/// Uma frase nas duas línguas, lado a lado. O resto é como em `format!`.
macro_rules! frase {
    ($pt:literal, $en:literal $(, $valor:expr)* $(,)?) => {
        if $crate::idioma::atual() == "en" { format!($en $(, $valor)*) } else { format!($pt $(, $valor)*) }
    };
}
pub(crate) use frase;

#[cfg(test)]
mod testes {
    use std::collections::BTreeSet;

    /// O que não muda de uma língua para a outra.
    const IGUAIS: [&str; 3] = ["Pandora", ".gguf", "--temp 0.7 --top-p 0.9"];

    /// Cada linha `'português': 'inglês',` do dicionário.
    fn dicionario() -> Vec<(&'static str, &'static str)> {
        include_str!("../ui/idioma.js")
            .lines()
            .filter_map(|l| l.strip_prefix("  '")?.split_once("': "))
            .collect()
    }

    fn da_tela() -> BTreeSet<&'static str> {
        let codigo = concat!(include_str!("../ui/app.js"), include_str!("../ui/markdown.js"));
        let mut frases: BTreeSet<&str> = ["frase('", "avisar('"]
            .iter()
            .flat_map(|chamada| codigo.split(chamada).skip(1))
            .filter_map(|resto| resto.split('\'').next())
            .collect();
        let (_, corpo) = include_str!("../ui/index.html").split_once("<body").unwrap();
        for pedaco in corpo.split('<').skip(1) {
            let (etiqueta, texto) = pedaco.split_once('>').unwrap();
            frases.insert(texto.trim());
            for rotulo in ["title=\"", "placeholder=\"", "aria-label=\""] {
                frases.extend(etiqueta.split(rotulo).skip(1).filter_map(|r| r.split('"').next()));
            }
        }
        frases.into_iter().filter(|f| !f.is_empty() && !IGUAIS.contains(f)).collect()
    }

    #[test]
    fn toda_frase_da_tela_tem_versao_em_ingles() {
        let traduzidas: BTreeSet<&str> = dicionario().into_iter().map(|(pt, _)| pt).collect();
        let faltam: Vec<_> = da_tela().difference(&traduzidas).copied().collect();
        assert!(faltam.is_empty(), "sem inglês em ui/idioma.js: {faltam:#?}");
    }

    #[test]
    fn dicionario_nao_tem_sobras_nem_valores_trocados() {
        let valores = |t: &'static str| -> BTreeSet<&str> {
            t.split('{').skip(1).filter_map(|r| r.split_once('}')).map(|(nome, _)| nome).collect()
        };
        let usadas = da_tela();
        for (pt, en) in dicionario() {
            // O nome do processador vem do programa e é traduzido na página.
            let do_programa = include_str!("hardware.rs").contains(&format!("\"{pt}\""));
            assert!(usadas.contains(pt) || do_programa, "ninguém usa: {pt}");
            assert_eq!(valores(pt), valores(en), "{pt}");
        }
    }
}
