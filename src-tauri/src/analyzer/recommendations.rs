use crate::domain::{
    AppSettings, HistorySummary, OptimizationRecommendation, ProcessInfo,
    RecommendationCategory, RecommendationSeverity, SystemSnapshot,
};

/// Analiza el estado actual del sistema, el historial reciente y los umbrales configurados
/// para generar recomendaciones informativas de optimización en Windows.
pub fn generate_recommendations(
    snapshot: &SystemSnapshot,
    processes: &[ProcessInfo],
    history: &HistorySummary,
    settings: &AppSettings,
) -> Vec<OptimizationRecommendation> {
    let mut recs = Vec::new();

    analyze_cpu(snapshot, history, &mut recs);
    analyze_memory(snapshot, &mut recs);
    analyze_storage(snapshot, settings, &mut recs);
    analyze_high_processes(processes, settings, &mut recs);
    analyze_uptime(snapshot, &mut recs);

    let has_alerts = recs.iter().any(|r| {
        matches!(
            r.severity,
            RecommendationSeverity::Critical | RecommendationSeverity::Warning
        )
    });

    if !has_alerts {
        recs.push(OptimizationRecommendation {
            id: "system-optimal".into(),
            severity: RecommendationSeverity::Optimal,
            category: RecommendationCategory::System,
            title: "Rendimiento general equilibrado".into(),
            description: format!(
                "El uso de CPU ({:.1}%) y memoria RAM ({:.1}%) se mantiene dentro de márgenes saludables.",
                snapshot.cpu.global_usage_percent, snapshot.memory.usage_percent
            ),
            impact: "No se detectan cuellos de botella inmediatos que afecten la fluidez del equipo.".into(),
            suggested_actions: vec![
                "Mantén las actualizaciones de Windows y controladores al día.".into(),
                "Revisa periódicamente la pestaña Historial para detectar picos inusuales.".into(),
            ],
            related_process: None,
        });
    }

    recs.sort_by_key(|r| severity_rank(r.severity));
    recs
}

fn severity_rank(s: RecommendationSeverity) -> u8 {
    match s {
        RecommendationSeverity::Critical => 0,
        RecommendationSeverity::Warning => 1,
        RecommendationSeverity::Info => 2,
        RecommendationSeverity::Optimal => 3,
    }
}

fn analyze_cpu(
    snapshot: &SystemSnapshot,
    history: &HistorySummary,
    recs: &mut Vec<OptimizationRecommendation>,
) {
    let current = snapshot.cpu.global_usage_percent;
    let avg = history.avg_cpu_percent;
    let top_proc = snapshot.top_processes.first();

    if current >= 85.0 || (history.sample_count >= 5 && avg >= 75.0) {
        recs.push(OptimizationRecommendation {
            id: "cpu-high-load".into(),
            severity: RecommendationSeverity::Critical,
            category: RecommendationCategory::Cpu,
            title: "Carga elevada de procesador".into(),
            description: format!(
                "La CPU registra {:.1}% de uso actual (promedio reciente: {:.1}%).",
                current, avg
            ),
            impact: "Puede provocar lentitud en la interfaz, mayor temperatura y reducción de autonomía en portátiles.".into(),
            suggested_actions: vec![
                "Identifica en la pestaña Procesos qué aplicación lidera el consumo de CPU.".into(),
                "Cierra tareas en segundo plano o pestañas con reproducción multimedia que no estés usando.".into(),
                "Verifica en el plan de energía de Windows si estás en modo Equilibrado o Alto rendimiento.".into(),
            ],
            related_process: top_proc.map(|p| p.name.clone()),
        });
    } else if current >= 65.0 {
        recs.push(OptimizationRecommendation {
            id: "cpu-moderate-load".into(),
            severity: RecommendationSeverity::Warning,
            category: RecommendationCategory::Cpu,
            title: "Uso moderado-alto de CPU".into(),
            description: format!(
                "El procesador opera al {:.1}% de su capacidad total.",
                current
            ),
            impact: "Cargas sostenidas por encima del 65% reducen el margen para tareas interactivas.".into(),
            suggested_actions: vec![
                "Revisa si hay indexación de archivos, compilaciones o análisis antivirus en curso.".into(),
                "Deshabilita aplicaciones de inicio innecesarias desde el Administrador de tareas de Windows.".into(),
            ],
            related_process: top_proc.map(|p| p.name.clone()),
        });
    }
}

fn analyze_memory(snapshot: &SystemSnapshot, recs: &mut Vec<OptimizationRecommendation>) {
    let ram_pct = snapshot.memory.usage_percent;
    let avail_gb = snapshot.memory.available_bytes as f64 / (1024.0 * 1024.0 * 1024.0);

    if ram_pct >= 88.0 {
        recs.push(OptimizationRecommendation {
            id: "ram-critical".into(),
            severity: RecommendationSeverity::Critical,
            category: RecommendationCategory::Memory,
            title: "Memoria RAM casi agotada".into(),
            description: format!(
                "Se está utilizando el {:.1}% de la RAM física (solo quedan {:.2} GB disponibles).",
                ram_pct, avail_gb
            ),
            impact: "Windows recurrirá intensivamente al archivo de paginación en disco, causando bloqueos y microcortes.".into(),
            suggested_actions: vec![
                "Cierra aplicaciones pesadas (navegadores con muchas pestañas, máquinas virtuales o editores) que no necesites.".into(),
                "Ordena la tabla de Procesos por memoria para detectar fugas o consumos excesivos.".into(),
                "Si el problema es frecuente, evalúa ampliar la memoria RAM física del equipo.".into(),
            ],
            related_process: None,
        });
    } else if ram_pct >= 75.0 {
        recs.push(OptimizationRecommendation {
            id: "ram-warning".into(),
            severity: RecommendationSeverity::Warning,
            category: RecommendationCategory::Memory,
            title: "Consumo elevado de memoria RAM".into(),
            description: format!(
                "La memoria RAM está al {:.1}% de ocupación ({:.2} GB libres).",
                ram_pct, avail_gb
            ),
            impact: "Queda poco margen para abrir nuevas aplicaciones sin paginación.".into(),
            suggested_actions: vec![
                "Activa la suspensión de pestañas inactivas en tu navegador web.".into(),
                "Revisa los procesos residentes en la bandeja del sistema.".into(),
            ],
            related_process: None,
        });
    }

    if snapshot.memory.swap_total_bytes > 0 && snapshot.memory.swap_percent >= 65.0 {
        recs.push(OptimizationRecommendation {
            id: "swap-high".into(),
            severity: RecommendationSeverity::Info,
            category: RecommendationCategory::Memory,
            title: "Uso significativo de memoria virtual (paginación)".into(),
            description: format!(
                "El archivo de paginación registra un {:.1}% de uso.",
                snapshot.memory.swap_percent
            ),
            impact: "El intercambio frecuente entre RAM y disco incrementa la latencia de respuesta.".into(),
            suggested_actions: vec![
                "Reiniciar aplicaciones abiertas desde hace varios días ayuda a liberar memoria comprometida.".into(),
            ],
            related_process: None,
        });
    }
}

fn analyze_storage(
    snapshot: &SystemSnapshot,
    settings: &AppSettings,
    recs: &mut Vec<OptimizationRecommendation>,
) {
    for drive in &snapshot.drives {
        if drive.usage_percent >= 92.0 {
            recs.push(OptimizationRecommendation {
                id: format!("disk-critical-{}", drive.mount_point),
                severity: RecommendationSeverity::Critical,
                category: RecommendationCategory::Storage,
                title: format!("Espacio crítico en unidad {}", drive.mount_point),
                description: format!(
                    "La unidad {} ({}) está al {:.1}% de su capacidad.",
                    drive.mount_point, drive.name, drive.usage_percent
                ),
                impact: "La falta de espacio libre impide actualizaciones de Windows, degrada SSDs y puede provocar fallos al guardar archivos.".into(),
                suggested_actions: vec![
                    "Ejecuta el Sensor de almacenamiento en Configuración de Windows > Sistema > Almacenamiento.".into(),
                    "Limpia archivos temporales, descargas antiguas y vacía la Papelera de reciclaje.".into(),
                    "Considera mover archivos multimedia pesados a otra unidad o almacenamiento externo.".into(),
                ],
                related_process: None,
            });
        } else if drive.usage_percent >= settings.disk_warning_threshold_percent {
            recs.push(OptimizationRecommendation {
                id: format!("disk-warning-{}", drive.mount_point),
                severity: RecommendationSeverity::Warning,
                category: RecommendationCategory::Storage,
                title: format!("Espacio reducido en unidad {}", drive.mount_point),
                description: format!(
                    "La unidad {} supera el umbral configurado ({:.1}% ocupado).",
                    drive.mount_point, drive.usage_percent
                ),
                impact: "Conviene liberar espacio antes de que afecte el rendimiento de escritura.".into(),
                suggested_actions: vec![
                    "Revisa carpetas de descargas, cachés de aplicaciones o instaladores antiguos.".into(),
                    "Usa el Liberador de espacio en disco de Windows para limpiar restos de actualizaciones.".into(),
                ],
                related_process: None,
            });
        }
    }
}

fn analyze_high_processes(
    processes: &[ProcessInfo],
    settings: &AppSettings,
    recs: &mut Vec<OptimizationRecommendation>,
) {
    let high_procs: Vec<&ProcessInfo> = processes
        .iter()
        .filter(|p| p.is_high_consumption)
        .take(3)
        .collect();

    if high_procs.is_empty() {
        return;
    }

    for proc_ in high_procs {
        let mem_mb = proc_.memory_bytes / (1024 * 1024);
        let reason = match (proc_.is_high_cpu, proc_.is_high_memory) {
            (true, true) => format!(
                "supera los umbrales de CPU ({:.1}% >= {:.0}%) y RAM ({} MB >= {} MB)",
                proc_.cpu_percent,
                settings.cpu_high_threshold_percent,
                mem_mb,
                settings.memory_high_threshold_mb
            ),
            (true, false) => format!(
                "supera el umbral de CPU ({:.1}% >= {:.0}%)",
                proc_.cpu_percent, settings.cpu_high_threshold_percent
            ),
            (false, true) => format!(
                "supera el umbral de RAM ({} MB >= {} MB)",
                mem_mb, settings.memory_high_threshold_mb
            ),
            (false, false) => continue,
        };

        recs.push(OptimizationRecommendation {
            id: format!("proc-high-{}-{}", proc_.pid, proc_.name),
            severity: RecommendationSeverity::Info,
            category: RecommendationCategory::Processes,
            title: format!("Proceso destacado: {} (PID {})", proc_.name, proc_.pid),
            description: format!("El proceso {} {}.", proc_.name, reason),
            impact: "Concentra una fracción importante de los recursos activos del equipo.".into(),
            suggested_actions: vec![
                "Si no estás utilizando activamente esta aplicación, considera cerrarla desde su ventana principal.".into(),
                "Evita finalizar procesos del sistema Windows si no conoces su función.".into(),
            ],
            related_process: Some(proc_.name.clone()),
        });
    }
}

fn analyze_uptime(snapshot: &SystemSnapshot, recs: &mut Vec<OptimizationRecommendation>) {
    let days = snapshot.uptime_seconds / 86_400;
    if days >= 7 {
        recs.push(OptimizationRecommendation {
            id: "system-long-uptime".into(),
            severity: RecommendationSeverity::Info,
            category: RecommendationCategory::System,
            title: format!("Equipo encendido durante {} días seguidos", days),
            description: "El sistema operativo lleva más de una semana sin un reinicio completo.".into(),
            impact: "Con el paso de los días pueden acumularse procesos residentes y actualizaciones pendientes.".into(),
            suggested_actions: vec![
                "Guarda tu trabajo y realiza un reinicio completo (no solo suspensión) cuando sea conveniente.".into(),
            ],
            related_process: None,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{CpuMetrics, MemoryMetrics, StorageDrive};

    fn base_snapshot() -> SystemSnapshot {
        SystemSnapshot {
            timestamp: 1_700_000_000,
            host_name: "PC-TEST".into(),
            os_version: "Windows 11".into(),
            uptime_seconds: 3600,
            cpu: CpuMetrics {
                brand: "Ryzen".into(),
                physical_cores: 8,
                logical_cores: 16,
                global_usage_percent: 20.0,
                average_frequency_mhz: 3600,
                cores: vec![],
            },
            memory: MemoryMetrics {
                total_bytes: 16 * 1024 * 1024 * 1024,
                used_bytes: 6 * 1024 * 1024 * 1024,
                available_bytes: 10 * 1024 * 1024 * 1024,
                usage_percent: 37.5,
                swap_total_bytes: 4 * 1024 * 1024 * 1024,
                swap_used_bytes: 512 * 1024 * 1024,
                swap_percent: 12.5,
            },
            drives: vec![StorageDrive {
                name: "Sistema".into(),
                mount_point: "C:\\".into(),
                file_system: "NTFS".into(),
                kind: "SSD".into(),
                total_bytes: 500 * 1024 * 1024 * 1024,
                used_bytes: 200 * 1024 * 1024 * 1024,
                available_bytes: 300 * 1024 * 1024 * 1024,
                usage_percent: 40.0,
                is_removable: false,
            }],
            process_count: 100,
            high_consumption_count: 0,
            top_processes: vec![],
        }
    }

    #[test]
    fn emits_optimal_when_healthy() {
        let snap = base_snapshot();
        let history = HistorySummary {
            points: vec![],
            avg_cpu_percent: 20.0,
            max_cpu_percent: 30.0,
            avg_ram_percent: 37.5,
            max_ram_percent: 40.0,
            sample_count: 10,
        };
        let recs = generate_recommendations(&snap, &[], &history, &AppSettings::default());
        assert_eq!(recs.len(), 1);
        assert_eq!(recs[0].severity, RecommendationSeverity::Optimal);
    }

    #[test]
    fn emits_critical_for_high_ram_and_full_disk() {
        let mut snap = base_snapshot();
        snap.memory.usage_percent = 92.0;
        snap.drives[0].usage_percent = 95.0;

        let history = HistorySummary {
            points: vec![],
            avg_cpu_percent: 25.0,
            max_cpu_percent: 30.0,
            avg_ram_percent: 90.0,
            max_ram_percent: 92.0,
            sample_count: 5,
        };
        let recs = generate_recommendations(&snap, &[], &history, &AppSettings::default());
        assert!(recs
            .iter()
            .any(|r| r.id == "ram-critical" && r.severity == RecommendationSeverity::Critical));
        assert!(recs
            .iter()
            .any(|r| r.id == "disk-critical-C:\\" && r.severity == RecommendationSeverity::Critical));
    }
}
