//! Tudo que depende do sistema operacional fica aqui.

use std::path::Path;
use std::process::Command;

/// Espaço e formato do disco onde o launcher está.
#[derive(serde::Serialize, Clone, Debug, Default)]
pub struct Disco {
    pub livre: u64,
    pub total: u64,
    pub formato: String,
}

pub use so::*;

#[cfg(windows)]
mod so {
    use super::*;
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::io::AsRawHandle;
    use std::os::windows::process::CommandExt;
    use std::process::Child;
    use std::sync::atomic::{AtomicPtr, Ordering};
    use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HANDLE, WAIT_ABANDONED, WAIT_OBJECT_0};
    use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;
    use windows_sys::Win32::Storage::FileSystem::{GetDiskFreeSpaceExW, GetVolumeInformationW, GetVolumePathNameW};
    use windows_sys::Win32::System::Console::{AttachConsole, ATTACH_PARENT_PROCESS};
    use windows_sys::Win32::System::JobObjects::*;
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    use windows_sys::Win32::System::Threading::{
        CreateEventW, CreateMutexW, GetProcessIoCounters, SetEvent, WaitForSingleObject, IO_COUNTERS,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        AllowSetForegroundWindow, MessageBoxW, ASFW_ANY, MB_ICONINFORMATION, MB_SETFOREGROUND,
    };

    pub const MOTOR: &str = "llama-server.exe";
    const SEM_JANELA: u32 = 0x0800_0000;

    fn largo(s: impl AsRef<std::ffi::OsStr>) -> Vec<u16> {
        s.as_ref().encode_wide().chain([0]).collect()
    }

    /// Aproveita o terminal de onde o programa foi chamado, se houver um. Com
    /// dois cliques não há, e nenhuma janela preta aparece.
    pub fn preparar_console() {
        // SAFETY: chamada sem ponteiros.
        unsafe { AttachConsole(ATTACH_PARENT_PROCESS) };
    }

    /// A língua em que o Windows aparece. Sem versão nossa, vale o inglês.
    pub fn idioma() -> &'static str {
        // SAFETY: chamada sem ponteiros.
        let lingua = unsafe { GetUserDefaultUILanguage() };
        // Os 10 primeiros bits são a língua, sem o país: 0x16 é o português.
        if lingua & 0x3ff == 0x16 { "pt" } else { "en" }
    }

    pub fn avisar(texto: &str) {
        let (texto, titulo) = (largo(texto), largo("Pandora"));
        // SAFETY: os dois textos terminam em zero e vivem até a caixa fechar.
        unsafe {
            MessageBoxW(std::ptr::null_mut(), texto.as_ptr(), titulo.as_ptr(), MB_ICONINFORMATION | MB_SETFOREGROUND)
        };
    }

    /// `(total, livre)` em bytes.
    pub fn memoria() -> (u64, u64) {
        // SAFETY: a estrutura é zerada e recebe o próprio tamanho, como a API pede.
        unsafe {
            let mut m: MEMORYSTATUSEX = std::mem::zeroed();
            m.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
            GlobalMemoryStatusEx(&mut m);
            (m.ullTotalPhys, m.ullAvailPhys)
        }
    }

    pub fn disco(pasta: &Path) -> Disco {
        let caminho = largo(pasta);
        let mut d = Disco::default();
        let mut volume = [0u16; 261];
        let mut formato = [0u16; 32];
        // SAFETY: os buffers vivem até o fim do bloco e os tamanhos são os reais.
        unsafe {
            GetDiskFreeSpaceExW(caminho.as_ptr(), &mut d.livre, &mut d.total, std::ptr::null_mut());
            if GetVolumePathNameW(caminho.as_ptr(), volume.as_mut_ptr(), volume.len() as u32) != 0 {
                GetVolumeInformationW(
                    volume.as_ptr(),
                    std::ptr::null_mut(),
                    0,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    formato.as_mut_ptr(),
                    formato.len() as u32,
                );
            }
        }
        let fim = formato.iter().position(|c| *c == 0).unwrap_or(0);
        d.formato = String::from_utf16_lossy(&formato[..fim]);
        d
    }

    /// Sinal entre duas cópias do programa: "abra a janela do chat de novo".
    static PEDIDO: AtomicPtr<core::ffi::c_void> = AtomicPtr::new(std::ptr::null_mut());

    /// `false` se já houver outro launcher aberto nesta sessão do Windows. Ele é
    /// avisado: abrir de novo é o jeito natural de voltar a um chat fechado.
    pub fn unico() -> bool {
        let (evento, mutex) = (largo("Local\\pandora-abrir"), largo("Local\\pandora"));
        // SAFETY: nomes terminados em zero. Os dois ficam abertos até o processo sair.
        unsafe {
            let evento = CreateEventW(std::ptr::null(), 0, 0, evento.as_ptr());
            PEDIDO.store(evento, Ordering::SeqCst);
            let mutex = CreateMutexW(std::ptr::null(), 1, mutex.as_ptr());
            if GetLastError() != ERROR_ALREADY_EXISTS {
                return true;
            }
            // Deixa a outra cópia trazer a janela para a frente.
            AllowSetForegroundWindow(ASFW_ANY);
            SetEvent(evento);
            // Se ela estava terminando de encerrar, o lugar fica vago em seguida. Mas
            // se já tinha atendido o aviso, quem a fechou depois foi a pessoa.
            let vago = matches!(WaitForSingleObject(mutex, 3000), WAIT_OBJECT_0 | WAIT_ABANDONED);
            vago && pediram_janela()
        }
    }

    pub fn pediram_janela() -> bool {
        // SAFETY: evento criado em `unico`; com prazo zero, só consulta.
        unsafe { WaitForSingleObject(PEDIDO.load(Ordering::SeqCst), 0) == WAIT_OBJECT_0 }
    }

    /// Grupo que encerra o motor junto com o launcher, mesmo se ele travar ou
    /// a janela for fechada no X.
    pub struct Grupo(HANDLE);
    // SAFETY: um HANDLE de job pode ser usado de qualquer thread.
    unsafe impl Send for Grupo {}
    unsafe impl Sync for Grupo {}

    impl Grupo {
        pub fn novo() -> Self {
            // SAFETY: estrutura zerada com o tamanho informado à API.
            unsafe {
                let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
                let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
                info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
                SetInformationJobObject(
                    job,
                    JobObjectExtendedLimitInformation,
                    &info as *const _ as *const _,
                    std::mem::size_of_val(&info) as u32,
                );
                Grupo(job)
            }
        }

        pub fn incluir(&self, filho: &Child) {
            // SAFETY: os dois handles estão abertos.
            unsafe { AssignProcessToJobObject(self.0, filho.as_raw_handle() as HANDLE) };
        }
    }

    impl Drop for Grupo {
        fn drop(&mut self) {
            // SAFETY: handle criado por nós e fechado uma única vez.
            unsafe { CloseHandle(self.0) };
        }
    }

    /// Bytes que o processo já leu, usados na barra de carregamento.
    pub fn bytes_lidos(filho: &Child) -> u64 {
        // SAFETY: handle aberto e estrutura de saída válida.
        unsafe {
            let mut c: IO_COUNTERS = std::mem::zeroed();
            GetProcessIoCounters(filho.as_raw_handle() as HANDLE, &mut c);
            c.ReadTransferCount
        }
    }

    pub fn sem_janela(cmd: &mut Command) {
        cmd.creation_flags(SEM_JANELA);
    }

    /// Sai da pasta do pendrive: um programa que continue aberto com ela como
    /// pasta atual impediria a remoção segura.
    fn fora_do_pendrive(programa: impl AsRef<std::ffi::OsStr>) -> Command {
        let mut c = Command::new(programa);
        c.current_dir(std::env::temp_dir());
        c
    }

    /// Abre em janela privada: sem histórico, cache em disco ou extensões. Sem
    /// nenhum destes navegadores, usa o padrão do Windows numa janela comum.
    pub fn abrir_navegador(url: &str) -> bool {
        const EDGE: &str = r"Microsoft\Edge\Application\msedge.exe";
        const CHROME: &str = r"Google\Chrome\Application\chrome.exe";
        let app = format!("--app={url}");
        let candidatos = [
            ("ProgramFiles(x86)", EDGE, ["--inprivate", &app]),
            ("ProgramFiles", EDGE, ["--inprivate", &app]),
            ("ProgramFiles", CHROME, ["--incognito", &app]),
            ("ProgramFiles(x86)", CHROME, ["--incognito", &app]),
            ("LOCALAPPDATA", CHROME, ["--incognito", &app]),
            ("ProgramFiles", r"BraveSoftware\Brave-Browser\Application\brave.exe", ["--incognito", &app]),
            ("ProgramFiles", r"Mozilla Firefox\firefox.exe", ["-private-window", url]),
        ];
        for (var, resto, args) in candidatos {
            let Some(base) = std::env::var_os(var) else { continue };
            let exe = Path::new(&base).join(resto);
            if exe.is_file() && fora_do_pendrive(exe).args(args).spawn().is_ok() {
                return true;
            }
        }
        fora_do_pendrive("rundll32").arg("url.dll,FileProtocolHandler").arg(url).spawn().is_ok()
    }

    pub fn abrir_pasta(pasta: &Path) -> bool {
        fora_do_pendrive("explorer").arg(pasta).spawn().is_ok()
    }
}

#[cfg(not(windows))]
mod so {
    use super::*;
    use std::process::Child;

    pub const MOTOR: &str = "llama-server";

    pub fn preparar_console() {}

    pub fn idioma() -> &'static str {
        let definida = ["LC_ALL", "LC_MESSAGES", "LANG"].iter().find_map(|v| std::env::var(v).ok().filter(|l| !l.is_empty()));
        if definida.is_some_and(|l| l.starts_with("pt")) { "pt" } else { "en" }
    }

    /// O texto já saiu no terminal.
    pub fn avisar(_: &str) {}

    pub fn memoria() -> (u64, u64) {
        let texto = std::fs::read_to_string("/proc/meminfo").unwrap_or_default();
        let ler = |chave: &str| {
            texto
                .lines()
                .find_map(|l| l.strip_prefix(chave)?.split_whitespace().next()?.parse::<u64>().ok())
                .unwrap_or(0)
                * 1024
        };
        (ler("MemTotal:"), ler("MemAvailable:"))
    }

    pub fn disco(_: &Path) -> Disco {
        Disco::default()
    }

    pub fn unico() -> bool {
        true
    }

    pub fn pediram_janela() -> bool {
        false
    }

    pub struct Grupo;
    impl Grupo {
        pub fn novo() -> Self {
            Grupo
        }
        pub fn incluir(&self, _: &Child) {}
    }

    pub fn bytes_lidos(filho: &Child) -> u64 {
        std::fs::read_to_string(format!("/proc/{}/io", filho.id()))
            .ok()
            .and_then(|t| t.lines().next()?.strip_prefix("rchar: ")?.parse().ok())
            .unwrap_or(0)
    }

    pub fn sem_janela(_: &mut Command) {}

    pub fn abrir_navegador(url: &str) -> bool {
        Command::new("xdg-open").arg(url).spawn().is_ok()
    }

    pub fn abrir_pasta(pasta: &Path) -> bool {
        Command::new("xdg-open").arg(pasta).spawn().is_ok()
    }
}
