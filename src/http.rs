//! Servidor HTTP mínimo para a página local: um pedido por conexão.
//!
//! O navegador abre várias conexões de uma vez, e algumas à toa. Cada uma tem a
//! própria thread, então nenhuma fica presa esperando outra.

use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::time::Duration;

const MAX_CABECALHO: u64 = 32 << 10;
/// Quanto uma conexão pode ficar aberta sem pedir nada.
const PRAZO: Duration = Duration::from_secs(60);

pub struct Pedido {
    pub metodo: String,
    /// Sem o que vem depois do `?`.
    pub caminho: String,
    cabecalhos: Vec<(String, String)>,
    tamanho: u64,
    conexao: BufReader<TcpStream>,
}

pub fn servir(porta: TcpListener, atender: impl Fn(Pedido) -> io::Result<()> + Clone + Send + 'static) {
    loop {
        let Ok((conexao, _)) = porta.accept() else {
            std::thread::sleep(Duration::from_millis(50));
            continue;
        };
        let atender = atender.clone();
        // Erro aqui é o navegador fechando a conexão; não há o que fazer.
        let _ = std::thread::Builder::new().spawn(move || Pedido::ler(conexao).and_then(atender));
    }
}

fn invalido() -> io::Error {
    io::ErrorKind::InvalidData.into()
}

impl Pedido {
    fn ler(conexao: TcpStream) -> io::Result<Self> {
        conexao.set_read_timeout(Some(PRAZO))?;
        conexao.set_nodelay(true)?;
        let mut conexao = BufReader::new(conexao);
        let mut inicio = (&mut conexao).take(MAX_CABECALHO);
        let mut linha = || -> io::Result<String> {
            let mut b = Vec::new();
            inicio.read_until(b'\n', &mut b)?;
            let t = String::from_utf8(b).map_err(|_| invalido())?;
            t.strip_suffix('\n').map(|t| t.trim_end_matches('\r').to_string()).ok_or_else(invalido)
        };

        let primeira = linha()?;
        let [metodo, alvo, versao] = primeira.split(' ').collect::<Vec<_>>()[..] else {
            return Err(invalido());
        };
        if !versao.starts_with("HTTP/1.") {
            return Err(invalido());
        }
        let mut cabecalhos = Vec::new();
        loop {
            let l = linha()?;
            if l.is_empty() {
                break;
            }
            let (nome, valor) = l.split_once(':').ok_or_else(invalido)?;
            cabecalhos.push((nome.to_string(), valor.trim().to_string()));
        }
        let mut p = Pedido {
            metodo: metodo.to_string(),
            caminho: alvo.split('?').next().unwrap_or("").to_string(),
            cabecalhos,
            tamanho: 0,
            conexao,
        };
        if p.cabecalho("Transfer-Encoding").is_some() {
            return Err(invalido()); // nenhum navegador envia texto assim
        }
        if let Some(t) = p.cabecalho("Content-Length") {
            p.tamanho = t.parse().map_err(|_| invalido())?;
        }
        Ok(p)
    }

    pub fn cabecalho(&self, nome: &str) -> Option<&str> {
        self.cabecalhos.iter().find(|(n, _)| n.eq_ignore_ascii_case(nome)).map(|(_, v)| v.as_str())
    }

    /// `None` se passar de `maximo`. A memória cresce com o que de fato chega,
    /// não com o tamanho anunciado.
    pub fn corpo(&mut self, maximo: u64) -> io::Result<Option<Vec<u8>>> {
        if self.tamanho > maximo {
            return Ok(None);
        }
        let mut b = Vec::new();
        (&mut self.conexao).take(self.tamanho).read_to_end(&mut b)?;
        if b.len() as u64 != self.tamanho {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        Ok(Some(b))
    }

    pub fn responder(mut self, status: u16, cabecalhos: &[(&str, &str)], corpo: &[u8]) -> io::Result<()> {
        let mut r = inicio(status, cabecalhos);
        r.push_str(&format!("Content-Length: {}\r\n\r\n", corpo.len()));
        let c = self.conexao.get_mut();
        c.write_all(r.as_bytes())?;
        c.write_all(corpo)?;
        // Fechar com dados por ler cancelaria a resposta: espera o outro lado.
        c.shutdown(Shutdown::Write)?;
        c.set_read_timeout(Some(Duration::from_secs(1)))?;
        io::copy(&mut self.conexao.take(1 << 30), &mut io::sink())?;
        Ok(())
    }

    /// Resposta enviada aos poucos, para o texto aparecer palavra a palavra.
    pub fn fluxo(self, status: u16, tipo: &str) -> io::Result<Fluxo> {
        let mut c = self.conexao.into_inner();
        let r = inicio(status, &[("Content-Type", tipo)]) + "Transfer-Encoding: chunked\r\n\r\n";
        c.write_all(r.as_bytes())?;
        Ok(Fluxo(c))
    }
}

fn inicio(status: u16, cabecalhos: &[(&str, &str)]) -> String {
    let mut r = format!("HTTP/1.1 {status} \r\nConnection: close\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\n");
    for (nome, valor) in cabecalhos {
        r.push_str(&format!("{nome}: {valor}\r\n"));
    }
    r
}

pub struct Fluxo(TcpStream);

impl Fluxo {
    /// Falha quando a janela fechou ou a pessoa clicou em "Parar".
    pub fn enviar(&mut self, dados: &[u8]) -> io::Result<()> {
        let mut bloco = format!("{:x}\r\n", dados.len()).into_bytes();
        bloco.extend_from_slice(dados);
        bloco.extend_from_slice(b"\r\n");
        self.0.write_all(&bloco)
    }

    pub fn fechar(mut self) -> io::Result<()> {
        self.0.write_all(b"0\r\n\r\n")
    }
}
