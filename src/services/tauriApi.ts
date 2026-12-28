import { invoke } from "@tauri-apps/api/core";
import { listen, UnlistenFn } from "@tauri-apps/api/event";
import type {
  AppSettings,
  HistorySummary,
  OptimizationRecommendation,
  ProcessInfo,
  StorageDrive,
  SystemSnapshot,
} from "../types/telemetry";

export const tauriApi = {
  getSystemSnapshot: (): Promise<SystemSnapshot> =>
    invoke<SystemSnapshot>("get_system_snapshot"),

  getProcesses: (): Promise<ProcessInfo[]> =>
    invoke<ProcessInfo[]>("get_processes"),

  getStorageInfo: (): Promise<StorageDrive[]> =>
    invoke<StorageDrive[]>("get_storage_info"),

  getHistory: (hours: number): Promise<HistorySummary> =>
    invoke<HistorySummary>("get_history", { hours }),

  getRecommendations: (): Promise<OptimizationRecommendation[]> =>
    invoke<OptimizationRecommendation[]>("get_recommendations"),

  getSettings: (): Promise<AppSettings> =>
    invoke<AppSettings>("get_settings"),

  updateSettings: (settings: AppSettings): Promise<AppSettings> =>
    invoke<AppSettings>("update_settings", { settings }),

  clearHistory: (): Promise<number> =>
    invoke<number>("clear_history"),

  onTelemetryUpdated: (
    handler: (snapshot: SystemSnapshot) => void
  ): Promise<UnlistenFn> =>
    listen<SystemSnapshot>("telemetry-updated", (event) => handler(event.payload)),
};
