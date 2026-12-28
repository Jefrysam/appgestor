use std::thread;
use std::time::Instant;

use chrono::Utc;
use sysinfo::{
    DiskKind, Disks, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind,
    MINIMUM_CPU_UPDATE_INTERVAL,
};

use crate::domain::{
    AppSettings, CpuCoreInfo, CpuMetrics, MemoryMetrics, ProcessInfo, StorageDrive,
    SystemSnapshot,
};

/// Encapsula la interacción directa con el sistema operativo Windows mediante `sysinfo`.
/// Mantiene estado persistente entre refrescos para calcular deltas reales de CPU y procesos.
pub struct SystemMonitor {
    system: System,
    disks: Disks,
    last_cpu_refresh: Instant,
}

impl SystemMonitor {
    pub fn new() -> Self {
        let mut system = System::new_all();
        let disks = Disks::new_with_refreshed_list();

        // sysinfo requiere un intervalo mínimo entre dos lecturas para obtener deltas de CPU precisos.
        thread::sleep(MINIMUM_CPU_UPDATE_INTERVAL);
        system.refresh_cpu_all();
        system.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            Self::process_refresh_kind(),
        );

        Self {
            system,
            disks,
            last_cpu_refresh: Instant::now(),
        }
    }

    fn process_refresh_kind() -> ProcessRefreshKind {
        ProcessRefreshKind::nothing()
            .with_cpu()
            .with_memory()
            .with_disk_usage()
            .with_exe(UpdateKind::OnlyIfNotSet)
    }

    fn refresh_all(&mut self) {
        let elapsed = self.last_cpu_refresh.elapsed();
        if elapsed < MINIMUM_CPU_UPDATE_INTERVAL {
            thread::sleep(MINIMUM_CPU_UPDATE_INTERVAL - elapsed);
        }

        self.system.refresh_cpu_all();
        self.system.refresh_memory();
        self.system.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            Self::process_refresh_kind(),
        );
        self.disks.refresh(true);
        self.last_cpu_refresh = Instant::now();
    }

    pub fn collect_snapshot(&mut self, settings: &AppSettings) -> SystemSnapshot {
        self.refresh_all();

        let cpu = self.build_cpu_metrics();
        let memory = self.build_memory_metrics();
        let drives = self.build_storage_drives();
        let processes = self.build_processes(settings, cpu.logical_cores, memory.total_bytes);

        let process_count = processes.len();
        let high_consumption_count = processes.iter().filter(|p| p.is_high_consumption).count();
        let top_processes = processes.into_iter().take(8).collect();

        SystemSnapshot {
            timestamp: Utc::now().timestamp(),
            host_name: System::host_name().unwrap_or_else(|| "Equipo Windows".to_string()),
            os_version: System::long_os_version().unwrap_or_else(|| "Windows".to_string()),
            uptime_seconds: System::uptime(),
            cpu,
            memory,
            drives,
            process_count,
            high_consumption_count,
            top_processes,
        }
    }

    pub fn collect_processes(&mut self, settings: &AppSettings) -> Vec<ProcessInfo> {
        self.refresh_all();
        let logical_cores = self.system.cpus().len().max(1);
        let total_mem = self.system.total_memory();
        self.build_processes(settings, logical_cores, total_mem)
    }

    pub fn collect_storage(&mut self) -> Vec<StorageDrive> {
        self.disks.refresh(true);
        self.build_storage_drives()
    }

    fn build_cpu_metrics(&self) -> CpuMetrics {
        let cpus = self.system.cpus();
        let logical_cores = cpus.len();
        let physical_cores = self.system.physical_core_count().unwrap_or(logical_cores);

        let brand = cpus
            .first()
            .map(|c| c.brand().trim().to_string())
            .filter(|b| !b.is_empty())
            .unwrap_or_else(|| "Procesador x86_64".to_string());

        let cores: Vec<CpuCoreInfo> = cpus
            .iter()
            .enumerate()
            .map(|(idx, core)| CpuCoreInfo {
                id: idx,
                name: format!("Núcleo {}", idx + 1),
                usage_percent: round_two(core.cpu_usage().clamp(0.0, 100.0)),
                frequency_mhz: core.frequency(),
            })
            .collect();

        let average_frequency_mhz = if cores.is_empty() {
            0
        } else {
            cores.iter().map(|c| c.frequency_mhz).sum::<u64>() / cores.len() as u64
        };

        CpuMetrics {
            brand,
            physical_cores,
            logical_cores,
            global_usage_percent: round_two(self.system.global_cpu_usage().clamp(0.0, 100.0)),
            average_frequency_mhz,
            cores,
        }
    }

    fn build_memory_metrics(&self) -> MemoryMetrics {
        let total = self.system.total_memory();
        let available = self.system.available_memory();
        let used = total.saturating_sub(available);
        let usage_percent = if total > 0 {
            round_two((used as f64 / total as f64 * 100.0) as f32)
        } else {
            0.0
        };

        let swap_total = self.system.total_swap();
        let swap_used = self.system.used_swap();
        let swap_percent = if swap_total > 0 {
            round_two((swap_used as f64 / swap_total as f64 * 100.0) as f32)
        } else {
            0.0
        };

        MemoryMetrics {
            total_bytes: total,
            used_bytes: used,
            available_bytes: available,
            usage_percent,
            swap_total_bytes: swap_total,
            swap_used_bytes: swap_used,
            swap_percent,
        }
    }

    fn build_storage_drives(&self) -> Vec<StorageDrive> {
        let mut drives: Vec<StorageDrive> = self
            .disks
            .iter()
            .filter(|d| d.total_space() > 0)
            .map(|disk| {
                let total = disk.total_space();
                let available = disk.available_space();
                let used = total.saturating_sub(available);
                let usage_percent = round_two((used as f64 / total as f64 * 100.0) as f32);

                let kind = match disk.kind() {
                    DiskKind::SSD => "SSD".to_string(),
                    DiskKind::HDD => "HDD".to_string(),
                    DiskKind::Unknown(_) => "Desconocido".to_string(),
                };

                let raw_name = disk.name().to_string_lossy().trim().to_string();
                let mount = disk.mount_point().to_string_lossy().to_string();
                let name = if raw_name.is_empty() {
                    format!("Unidad ({})", mount.trim_end_matches('\\'))
                } else {
                    raw_name
                };

                StorageDrive {
                    name,
                    mount_point: mount,
                    file_system: disk.file_system().to_string_lossy().to_string(),
                    kind,
                    total_bytes: total,
                    used_bytes: used,
                    available_bytes: available,
                    usage_percent,
                    is_removable: disk.is_removable(),
                }
            })
            .collect();

        drives.sort_by(|a, b| a.mount_point.cmp(&b.mount_point));
        drives
    }

    fn build_processes(
        &self,
        settings: &AppSettings,
        logical_cores: usize,
        total_memory_bytes: u64,
    ) -> Vec<ProcessInfo> {
        let core_divisor = logical_cores.max(1) as f32;
        let memory_threshold_bytes = settings.memory_high_threshold_mb.saturating_mul(1024 * 1024);

        let mut list: Vec<ProcessInfo> = self
            .system
            .processes()
            .iter()
            .filter(|(pid, proc_)| {
                // Excluir el proceso inactivo del sistema (PID 0 en Windows) para no distorsionar el uso de CPU.
                pid.as_u32() != 0 && !proc_.name().is_empty()
            })
            .map(|(pid, proc_)| {
                // Normalizamos por el número de núcleos lógicos para coincidir con la escala 0-100% del Administrador de tareas.
                let normalized_cpu = round_two((proc_.cpu_usage() / core_divisor).clamp(0.0, 100.0));
                let memory_bytes = proc_.memory();
                let memory_percent = if total_memory_bytes > 0 {
                    round_two((memory_bytes as f64 / total_memory_bytes as f64 * 100.0) as f32)
                } else {
                    0.0
                };

                let disk_usage = proc_.disk_usage();
                let is_high_cpu = normalized_cpu >= settings.cpu_high_threshold_percent;
                let is_high_memory = memory_bytes >= memory_threshold_bytes;

                ProcessInfo {
                    pid: pid.as_u32(),
                    name: proc_.name().to_string_lossy().to_string(),
                    cpu_percent: normalized_cpu,
                    memory_bytes,
                    memory_percent,
                    disk_read_bytes: disk_usage.read_bytes,
                    disk_write_bytes: disk_usage.written_bytes,
                    status: format!("{:?}", proc_.status()),
                    exe_path: proc_.exe().map(|p| p.to_string_lossy().to_string()),
                    is_high_cpu,
                    is_high_memory,
                    is_high_consumption: is_high_cpu || is_high_memory,
                }
            })
            .collect();

        list.sort_by(|a, b| {
            b.cpu_percent
                .partial_cmp(&a.cpu_percent)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| b.memory_bytes.cmp(&a.memory_bytes))
        });

        list
    }
}

fn round_two(val: f32) -> f32 {
    (val * 100.0).round() / 100.0
}
