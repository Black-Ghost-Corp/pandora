//! Descobre o que este computador tem: CPU, RAM e placas de vídeo.
//!
//! As GPUs vêm do Vulkan, a mesma API que o llama.cpp usa, então o que aparece
//! aqui é o que o motor de fato consegue usar.

use crate::plataforma;
use ash::vk;
use serde::Serialize;

#[derive(Serialize, Clone, Debug)]
pub struct Gpu {
    pub nome: String,
    /// `false` para GPU integrada, que divide a RAM com o processador.
    pub dedicada: bool,
    pub vram_total: u64,
    pub vram_livre: u64,
}

#[derive(Serialize, Clone, Debug)]
pub struct Hardware {
    /// Identifica a configuração para lembrar a escolha feita em cada PC.
    pub id: String,
    pub cpu: String,
    pub nucleos: usize,
    pub ram_total: u64,
    pub ram_livre: u64,
    pub gpus: Vec<Gpu>,
}

impl Hardware {
    pub fn detectar() -> Self {
        let (ram_total, ram_livre) = plataforma::memoria();
        let cpu = nome_cpu();
        let gpus = detectar_gpus();
        let mut base = format!("{cpu}|{}", ram_total >> 30);
        for g in &gpus {
            base.push('|');
            base.push_str(&g.nome);
        }
        Hardware {
            id: format!("{:016x}", fnv1a(base.as_bytes())),
            cpu,
            nucleos: std::thread::available_parallelism().map_or(1, |n| n.get()),
            ram_total,
            ram_livre,
            gpus,
        }
    }

    pub fn dedicadas(&self) -> impl Iterator<Item = &Gpu> {
        self.gpus.iter().filter(|g| g.dedicada)
    }
}

fn fnv1a(dados: &[u8]) -> u64 {
    dados.iter().fold(0xcbf29ce484222325, |h, b| {
        (h ^ *b as u64).wrapping_mul(0x100000001b3)
    })
}

#[cfg(target_arch = "x86_64")]
fn nome_cpu() -> String {
    use std::arch::x86_64::__cpuid;
    #[allow(unused_unsafe)]
    let bytes: Vec<u8> = unsafe {
        if __cpuid(0x8000_0000).eax < 0x8000_0004 {
            return "Processador desconhecido".into();
        }
        (0x8000_0002u32..=0x8000_0004)
            .flat_map(|f| {
                let r = __cpuid(f);
                [r.eax, r.ebx, r.ecx, r.edx]
            })
            .flat_map(|r| r.to_le_bytes())
            .take_while(|b| *b != 0)
            .collect()
    };
    let nome = String::from_utf8_lossy(&bytes);
    nome.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(not(target_arch = "x86_64"))]
fn nome_cpu() -> String {
    std::env::consts::ARCH.to_string()
}

/// Lista vazia significa "sem Vulkan": o motor usa a CPU.
fn detectar_gpus() -> Vec<Gpu> {
    let mut lista = Vec::new();
    // SAFETY: a instância só é usada aqui e é destruída antes de sair.
    unsafe {
        let Ok(entrada) = ash::Entry::load() else {
            return lista;
        };
        let app = vk::ApplicationInfo::default().api_version(vk::API_VERSION_1_1);
        let info = vk::InstanceCreateInfo::default().application_info(&app);
        let Ok(instancia) = entrada.create_instance(&info, None) else {
            return lista;
        };
        for placa in instancia.enumerate_physical_devices().unwrap_or_default() {
            if let Some(gpu) = descrever(&instancia, placa) {
                lista.push(gpu);
            }
        }
        instancia.destroy_instance(None);
    }
    lista.sort_by_key(|g| (!g.dedicada, std::cmp::Reverse(g.vram_total)));
    lista
}

unsafe fn descrever(instancia: &ash::Instance, placa: vk::PhysicalDevice) -> Option<Gpu> {
    let props = instancia.get_physical_device_properties(placa);
    let dedicada = match props.device_type {
        vk::PhysicalDeviceType::DISCRETE_GPU => true,
        vk::PhysicalDeviceType::INTEGRATED_GPU => false,
        _ => return None, // emuladas por software ou virtuais
    };
    let nome = props.device_name_as_c_str().ok()?.to_string_lossy().into_owned();
    // Camada de compatibilidade do Windows: repete uma placa que já está na lista.
    if nome.starts_with("Microsoft Direct3D12") {
        return None;
    }

    let informa_uso = props.api_version >= vk::API_VERSION_1_1
        && instancia
            .enumerate_device_extension_properties(placa)
            .unwrap_or_default()
            .iter()
            .any(|e| e.extension_name_as_c_str() == Ok(ash::ext::memory_budget::NAME));

    let mut orcamento = vk::PhysicalDeviceMemoryBudgetPropertiesEXT::default();
    let memoria = if informa_uso {
        let mut m = vk::PhysicalDeviceMemoryProperties2::default().push_next(&mut orcamento);
        instancia.get_physical_device_memory_properties2(placa, &mut m);
        m.memory_properties
    } else {
        instancia.get_physical_device_memory_properties(placa)
    };

    let (i, heap) = memoria
        .memory_heaps_as_slice()
        .iter()
        .enumerate()
        .filter(|(_, h)| h.flags.contains(vk::MemoryHeapFlags::DEVICE_LOCAL))
        .max_by_key(|(_, h)| h.size)?;
    let livre = if informa_uso {
        orcamento.heap_budget[i].saturating_sub(orcamento.heap_usage[i])
    } else {
        heap.size
    };
    Some(Gpu {
        nome,
        dedicada,
        vram_total: heap.size,
        vram_livre: livre.min(heap.size),
    })
}
