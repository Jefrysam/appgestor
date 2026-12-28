use std::path::Path;
use std::sync::Mutex;

use chrono::Utc;
use rusqlite::{params, Connection};

use crate::domain::{AppSettings, HistoryPoint, HistorySummary, SystemSnapshot};
use crate::error::{AppError, AppResult};

/// Repositorio SQLite encargado de persistir métricas históricas y configuración local.
pub struct SqliteRepository {
    conn: Mutex<Connection>,
}

impl SqliteRepository {
    pub fn new(db_path: &Path) -> AppResult<Self> {
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(db_path)?;
        let repo = Self {
            conn: Mutex::new(conn),
        };
        repo.initialize_schema()?;
        Ok(repo)
    }

    #[cfg(test)]
    pub fn in_memory() -> AppResult<Self> {
        let conn = Connection::open_in_memory()?;
        let repo = Self {
            conn: Mutex::new(conn),
        };
        repo.initialize_schema()?;
        Ok(repo)
    }

    fn initialize_schema(&self) -> AppResult<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| AppError::State("No se pudo bloquear la conexión SQLite".into()))?;

        conn.execute_batch(
            "
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;

            CREATE TABLE IF NOT EXISTS metric_history (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                timestamp INTEGER NOT NULL,
                cpu_percent REAL NOT NULL,
                ram_used_bytes INTEGER NOT NULL,
                ram_total_bytes INTEGER NOT NULL,
                ram_percent REAL NOT NULL,
                top_process_name TEXT,
                top_process_cpu REAL,
                process_count INTEGER NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_metric_history_timestamp
                ON metric_history(timestamp);

            CREATE TABLE IF NOT EXISTS settings (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                sampling_interval_secs INTEGER NOT NULL,
                retention_hours INTEGER NOT NULL,
                cpu_high_threshold_percent REAL NOT NULL,
                memory_high_threshold_mb INTEGER NOT NULL,
                disk_warning_threshold_percent REAL NOT NULL
            );
            ",
        )?;

        let defaults = AppSettings::default();
        conn.execute(
            "
            INSERT OR IGNORE INTO settings (
                id, sampling_interval_secs, retention_hours,
                cpu_high_threshold_percent, memory_high_threshold_mb,
                disk_warning_threshold_percent
            ) VALUES (1, ?1, ?2, ?3, ?4, ?5)
            ",
            params![
                defaults.sampling_interval_secs as i64,
                defaults.retention_hours as i64,
                defaults.cpu_high_threshold_percent as f64,
                defaults.memory_high_threshold_mb as i64,
                defaults.disk_warning_threshold_percent as f64,
            ],
        )?;

        Ok(())
    }

    pub fn record_snapshot(&self, snapshot: &SystemSnapshot) -> AppResult<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| AppError::State("No se pudo bloquear la conexión SQLite".into()))?;

        let top = snapshot.top_processes.first();
        let top_name = top.map(|p| p.name.as_str());
        let top_cpu = top.map(|p| p.cpu_percent as f64);

        conn.execute(
            "
            INSERT INTO metric_history (
                timestamp, cpu_percent, ram_used_bytes, ram_total_bytes,
                ram_percent, top_process_name, top_process_cpu, process_count
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
            ",
            params![
                snapshot.timestamp,
                snapshot.cpu.global_usage_percent as f64,
                snapshot.memory.used_bytes as i64,
                snapshot.memory.total_bytes as i64,
                snapshot.memory.usage_percent as f64,
                top_name,
                top_cpu,
                snapshot.process_count as i64,
            ],
        )?;

        Ok(())
    }

    pub fn query_history(&self, hours: u32) -> AppResult<HistorySummary> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| AppError::State("No se pudo bloquear la conexión SQLite".into()))?;

        let cutoff = Utc::now().timestamp() - (hours.max(1) as i64 * 3600);
        let mut stmt = conn.prepare(
            "
            SELECT id, timestamp, cpu_percent, ram_used_bytes, ram_total_bytes,
                   ram_percent, top_process_name, top_process_cpu, process_count
            FROM metric_history
            WHERE timestamp >= ?1
            ORDER BY timestamp ASC
            LIMIT 1500
            ",
        )?;

        let rows = stmt.query_map(params![cutoff], |row| {
            Ok(HistoryPoint {
                id: row.get(0)?,
                timestamp: row.get(1)?,
                cpu_percent: row.get::<_, f64>(2)? as f32,
                ram_used_bytes: row.get::<_, i64>(3)?.max(0) as u64,
                ram_total_bytes: row.get::<_, i64>(4)?.max(0) as u64,
                ram_percent: row.get::<_, f64>(5)? as f32,
                top_process_name: row.get(6)?,
                top_process_cpu: row.get::<_, Option<f64>>(7)?.map(|v| v as f32),
                process_count: row.get::<_, i64>(8)?.max(0) as usize,
            })
        })?;

        let mut points = Vec::new();
        for item in rows {
            points.push(item?);
        }

        let sample_count = points.len();
        if sample_count == 0 {
            return Ok(HistorySummary {
                points,
                avg_cpu_percent: 0.0,
                max_cpu_percent: 0.0,
                avg_ram_percent: 0.0,
                max_ram_percent: 0.0,
                sample_count: 0,
            });
        }

        let sum_cpu: f32 = points.iter().map(|p| p.cpu_percent).sum();
        let max_cpu = points
            .iter()
            .map(|p| p.cpu_percent)
            .fold(0.0_f32, f32::max);
        let sum_ram: f32 = points.iter().map(|p| p.ram_percent).sum();
        let max_ram = points
            .iter()
            .map(|p| p.ram_percent)
            .fold(0.0_f32, f32::max);

        Ok(HistorySummary {
            points,
            avg_cpu_percent: round_two(sum_cpu / sample_count as f32),
            max_cpu_percent: round_two(max_cpu),
            avg_ram_percent: round_two(sum_ram / sample_count as f32),
            max_ram_percent: round_two(max_ram),
            sample_count,
        })
    }

    pub fn prune_history(&self, retention_hours: u32) -> AppResult<usize> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| AppError::State("No se pudo bloquear la conexión SQLite".into()))?;
        let cutoff = Utc::now().timestamp() - (retention_hours.max(1) as i64 * 3600);
        let deleted = conn.execute(
            "DELETE FROM metric_history WHERE timestamp < ?1",
            params![cutoff],
        )?;
        Ok(deleted)
    }

    pub fn clear_history(&self) -> AppResult<usize> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| AppError::State("No se pudo bloquear la conexión SQLite".into()))?;
        let deleted = conn.execute("DELETE FROM metric_history", [])?;
        Ok(deleted)
    }

    pub fn get_settings(&self) -> AppResult<AppSettings> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| AppError::State("No se pudo bloquear la conexión SQLite".into()))?;

        let settings = conn.query_row(
            "
            SELECT sampling_interval_secs, retention_hours,
                   cpu_high_threshold_percent, memory_high_threshold_mb,
                   disk_warning_threshold_percent
            FROM settings
            WHERE id = 1
            ",
            [],
            |row| {
                Ok(AppSettings {
                    sampling_interval_secs: row.get::<_, i64>(0)?.max(1) as u64,
                    retention_hours: row.get::<_, i64>(1)?.max(1) as u32,
                    cpu_high_threshold_percent: row.get::<_, f64>(2)? as f32,
                    memory_high_threshold_mb: row.get::<_, i64>(3)?.max(64) as u64,
                    disk_warning_threshold_percent: row.get::<_, f64>(4)? as f32,
                })
            },
        )?;

        Ok(settings)
    }

    pub fn save_settings(&self, settings: &AppSettings) -> AppResult<AppSettings> {
        validate_settings(settings)?;

        let conn = self
            .conn
            .lock()
            .map_err(|_| AppError::State("No se pudo bloquear la conexión SQLite".into()))?;

        conn.execute(
            "
            UPDATE settings SET
                sampling_interval_secs = ?1,
                retention_hours = ?2,
                cpu_high_threshold_percent = ?3,
                memory_high_threshold_mb = ?4,
                disk_warning_threshold_percent = ?5
            WHERE id = 1
            ",
            params![
                settings.sampling_interval_secs as i64,
                settings.retention_hours as i64,
                settings.cpu_high_threshold_percent as f64,
                settings.memory_high_threshold_mb as i64,
                settings.disk_warning_threshold_percent as f64,
            ],
        )?;

        Ok(settings.clone())
    }
}

fn validate_settings(settings: &AppSettings) -> AppResult<()> {
    if !(1..=60).contains(&settings.sampling_interval_secs) {
        return Err(AppError::Validation(
            "El intervalo de muestreo debe estar entre 1 y 60 segundos.".into(),
        ));
    }
    if !(1..=720).contains(&settings.retention_hours) {
        return Err(AppError::Validation(
            "La retención de historial debe estar entre 1 y 720 horas.".into(),
        ));
    }
    if !(1.0..=100.0).contains(&settings.cpu_high_threshold_percent) {
        return Err(AppError::Validation(
            "El umbral de CPU elevado debe estar entre 1% y 100%.".into(),
        ));
    }
    if !(64..=65536).contains(&settings.memory_high_threshold_mb) {
        return Err(AppError::Validation(
            "El umbral de memoria elevada debe estar entre 64 MB y 65536 MB.".into(),
        ));
    }
    if !(50.0..=99.0).contains(&settings.disk_warning_threshold_percent) {
        return Err(AppError::Validation(
            "El umbral de alerta de almacenamiento debe estar entre 50% y 99%.".into(),
        ));
    }
    Ok(())
}

fn round_two(val: f32) -> f32 {
    (val * 100.0).round() / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{CpuMetrics, MemoryMetrics, ProcessInfo};

    fn sample_snapshot(ts: i64, cpu: f32, ram_pct: f32) -> SystemSnapshot {
        SystemSnapshot {
            timestamp: ts,
            host_name: "TEST-PC".into(),
            os_version: "Windows 11".into(),
            uptime_seconds: 3600,
            cpu: CpuMetrics {
                brand: "Test CPU".into(),
                physical_cores: 4,
                logical_cores: 8,
                global_usage_percent: cpu,
                average_frequency_mhz: 3200,
                cores: vec![],
            },
            memory: MemoryMetrics {
                total_bytes: 16 * 1024 * 1024 * 1024,
                used_bytes: 8 * 1024 * 1024 * 1024,
                available_bytes: 8 * 1024 * 1024 * 1024,
                usage_percent: ram_pct,
                swap_total_bytes: 0,
                swap_used_bytes: 0,
                swap_percent: 0.0,
            },
            drives: vec![],
            process_count: 120,
            high_consumption_count: 2,
            top_processes: vec![ProcessInfo {
                pid: 1234,
                name: "chrome.exe".into(),
                cpu_percent: 22.5,
                memory_bytes: 900 * 1024 * 1024,
                memory_percent: 5.5,
                disk_read_bytes: 0,
                disk_write_bytes: 0,
                status: "Run".into(),
                exe_path: None,
                is_high_cpu: true,
                is_high_memory: true,
                is_high_consumption: true,
            }],
        }
    }

    #[test]
    fn settings_roundtrip_and_validation() {
        let repo = SqliteRepository::in_memory().unwrap();
        let initial = repo.get_settings().unwrap();
        assert_eq!(initial.sampling_interval_secs, 3);

        let updated = AppSettings {
            sampling_interval_secs: 5,
            retention_hours: 48,
            cpu_high_threshold_percent: 20.0,
            memory_high_threshold_mb: 1024,
            disk_warning_threshold_percent: 90.0,
        };
        repo.save_settings(&updated).unwrap();
        let loaded = repo.get_settings().unwrap();
        assert_eq!(loaded.sampling_interval_secs, 5);
        assert_eq!(loaded.retention_hours, 48);

        let invalid = AppSettings {
            sampling_interval_secs: 0,
            ..updated
        };
        assert!(repo.save_settings(&invalid).is_err());
    }

    #[test]
    fn history_insert_query_and_clear() {
        let repo = SqliteRepository::in_memory().unwrap();
        let now = Utc::now().timestamp();
        repo.record_snapshot(&sample_snapshot(now - 60, 25.0, 50.0))
            .unwrap();
        repo.record_snapshot(&sample_snapshot(now, 45.0, 60.0))
            .unwrap();

        let summary = repo.query_history(1).unwrap();
        assert_eq!(summary.sample_count, 2);
        assert_eq!(summary.avg_cpu_percent, 35.0);
        assert_eq!(summary.max_cpu_percent, 45.0);
        assert_eq!(summary.avg_ram_percent, 55.0);

        let cleared = repo.clear_history().unwrap();
        assert_eq!(cleared, 2);
        let empty = repo.query_history(1).unwrap();
        assert_eq!(empty.sample_count, 0);
    }
}
