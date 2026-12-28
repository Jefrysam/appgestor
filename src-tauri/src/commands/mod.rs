use std::sync::Mutex;

use tauri::State;

use crate::analyzer::generate_recommendations;
use crate::domain::{
    AppSettings, HistorySummary, OptimizationRecommendation, ProcessInfo, StorageDrive,
    SystemSnapshot,
};
use crate::error::{AppError, AppResult};
use crate::monitor::SystemMonitor;
use crate::persistence::SqliteRepository;

pub struct AppState {
    pub monitor: Mutex<SystemMonitor>,
    pub repo: SqliteRepository,
}

#[tauri::command]
pub fn get_system_snapshot(state: State<'_, AppState>) -> AppResult<SystemSnapshot> {
    let settings = state.repo.get_settings()?;
    let mut monitor = state
        .monitor
        .lock()
        .map_err(|_| AppError::State("No se pudo acceder al monitor del sistema".into()))?;
    Ok(monitor.collect_snapshot(&settings))
}

#[tauri::command]
pub fn get_processes(state: State<'_, AppState>) -> AppResult<Vec<ProcessInfo>> {
    let settings = state.repo.get_settings()?;
    let mut monitor = state
        .monitor
        .lock()
        .map_err(|_| AppError::State("No se pudo acceder al monitor del sistema".into()))?;
    Ok(monitor.collect_processes(&settings))
}

#[tauri::command]
pub fn get_storage_info(state: State<'_, AppState>) -> AppResult<Vec<StorageDrive>> {
    let mut monitor = state
        .monitor
        .lock()
        .map_err(|_| AppError::State("No se pudo acceder al monitor del sistema".into()))?;
    Ok(monitor.collect_storage())
}

#[tauri::command]
pub fn get_history(hours: u32, state: State<'_, AppState>) -> AppResult<HistorySummary> {
    state.repo.query_history(hours)
}

#[tauri::command]
pub fn get_recommendations(
    state: State<'_, AppState>,
) -> AppResult<Vec<OptimizationRecommendation>> {
    let settings = state.repo.get_settings()?;
    let history = state.repo.query_history(1)?;

    let (snapshot, processes) = {
        let mut monitor = state
            .monitor
            .lock()
            .map_err(|_| AppError::State("No se pudo acceder al monitor del sistema".into()))?;
        let snap = monitor.collect_snapshot(&settings);
        let procs = monitor.collect_processes(&settings);
        (snap, procs)
    };

    Ok(generate_recommendations(
        &snapshot,
        &processes,
        &history,
        &settings,
    ))
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> AppResult<AppSettings> {
    state.repo.get_settings()
}

#[tauri::command]
pub fn update_settings(
    settings: AppSettings,
    state: State<'_, AppState>,
) -> AppResult<AppSettings> {
    state.repo.save_settings(&settings)
}

#[tauri::command]
pub fn clear_history(state: State<'_, AppState>) -> AppResult<usize> {
    state.repo.clear_history()
}
