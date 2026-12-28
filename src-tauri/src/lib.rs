mod analyzer;
mod commands;
mod domain;
mod error;
mod monitor;
mod persistence;

use std::sync::Mutex;
use std::time::Duration;

use tauri::{Emitter, Manager};

use commands::{
    clear_history, get_history, get_processes, get_recommendations, get_settings,
    get_storage_info, get_system_snapshot, update_settings, AppState,
};
use monitor::SystemMonitor;
use persistence::SqliteRepository;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let app_data_dir = app
                .path()
                .app_data_dir()
                .map_err(|e| format!("No se pudo resolver app_data_dir: {e}"))?;
            let db_path = app_data_dir.join("resourcewatch.db");

            let repo = SqliteRepository::new(&db_path)?;
            let monitor = SystemMonitor::new();

            app.manage(AppState {
                monitor: Mutex::new(monitor),
                repo,
            });

            let app_handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let mut tick_counter: u64 = 0;
                loop {
                    let state = app_handle.state::<AppState>();
                    let settings = state.repo.get_settings().unwrap_or_default();

                    let snapshot_opt = {
                        if let Ok(mut guard) = state.monitor.lock() {
                            Some(guard.collect_snapshot(&settings))
                        } else {
                            None
                        }
                    };

                    if let Some(snapshot) = snapshot_opt {
                        let _ = state.repo.record_snapshot(&snapshot);
                        let _ = app_handle.emit("telemetry-updated", &snapshot);

                        tick_counter = tick_counter.wrapping_add(1);
                        if tick_counter % 60 == 0 {
                            let _ = state.repo.prune_history(settings.retention_hours);
                        }
                    }

                    tokio::time::sleep(Duration::from_secs(settings.sampling_interval_secs.max(1)))
                        .await;
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_system_snapshot,
            get_processes,
            get_storage_info,
            get_history,
            get_recommendations,
            get_settings,
            update_settings,
            clear_history,
        ])
        .run(tauri::generate_context!())
        .expect("Error al ejecutar ResourceWatch");
}
