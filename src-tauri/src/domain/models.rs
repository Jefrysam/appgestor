use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CpuCoreInfo {
    pub id: usize,
    pub name: String,
    pub usage_percent: f32,
    pub frequency_mhz: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CpuMetrics {
    pub brand: String,
    pub physical_cores: usize,
    pub logical_cores: usize,
    pub global_usage_percent: f32,
    pub average_frequency_mhz: u64,
    pub cores: Vec<CpuCoreInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MemoryMetrics {
    pub total_bytes: u64,
    pub used_bytes: u64,
    pub available_bytes: u64,
    pub usage_percent: f32,
    pub swap_total_bytes: u64,
    pub swap_used_bytes: u64,
    pub swap_percent: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageDrive {
    pub name: String,
    pub mount_point: String,
    pub file_system: String,
    pub kind: String,
    pub total_bytes: u64,
    pub used_bytes: u64,
    pub available_bytes: u64,
    pub usage_percent: f32,
    pub is_removable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub cpu_percent: f32,
    pub memory_bytes: u64,
    pub memory_percent: f32,
    pub disk_read_bytes: u64,
    pub disk_write_bytes: u64,
    pub status: String,
    pub exe_path: Option<String>,
    pub is_high_cpu: bool,
    pub is_high_memory: bool,
    pub is_high_consumption: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemSnapshot {
    pub timestamp: i64,
    pub host_name: String,
    pub os_version: String,
    pub uptime_seconds: u64,
    pub cpu: CpuMetrics,
    pub memory: MemoryMetrics,
    pub drives: Vec<StorageDrive>,
    pub process_count: usize,
    pub high_consumption_count: usize,
    pub top_processes: Vec<ProcessInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryPoint {
    pub id: i64,
    pub timestamp: i64,
    pub cpu_percent: f32,
    pub ram_used_bytes: u64,
    pub ram_total_bytes: u64,
    pub ram_percent: f32,
    pub top_process_name: Option<String>,
    pub top_process_cpu: Option<f32>,
    pub process_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistorySummary {
    pub points: Vec<HistoryPoint>,
    pub avg_cpu_percent: f32,
    pub max_cpu_percent: f32,
    pub avg_ram_percent: f32,
    pub max_ram_percent: f32,
    pub sample_count: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RecommendationSeverity {
    Critical,
    Warning,
    Info,
    Optimal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RecommendationCategory {
    Cpu,
    Memory,
    Storage,
    Processes,
    System,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OptimizationRecommendation {
    pub id: String,
    pub severity: RecommendationSeverity,
    pub category: RecommendationCategory,
    pub title: String,
    pub description: String,
    pub impact: String,
    pub suggested_actions: Vec<String>,
    pub related_process: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub sampling_interval_secs: u64,
    pub retention_hours: u32,
    pub cpu_high_threshold_percent: f32,
    pub memory_high_threshold_mb: u64,
    pub disk_warning_threshold_percent: f32,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            sampling_interval_secs: 3,
            retention_hours: 24,
            cpu_high_threshold_percent: 15.0,
            memory_high_threshold_mb: 512,
            disk_warning_threshold_percent: 85.0,
        }
    }
}
