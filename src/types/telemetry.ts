export interface CpuCoreInfo {
  id: number;
  name: string;
  usagePercent: number;
  frequencyMhz: number;
}

export interface CpuMetrics {
  brand: string;
  physicalCores: number;
  logicalCores: number;
  globalUsagePercent: number;
  averageFrequencyMhz: number;
  cores: CpuCoreInfo[];
}

export interface MemoryMetrics {
  totalBytes: number;
  usedBytes: number;
  availableBytes: number;
  usagePercent: number;
  swapTotalBytes: number;
  swapUsedBytes: number;
  swapPercent: number;
}

export interface StorageDrive {
  name: string;
  mountPoint: string;
  fileSystem: string;
  kind: string;
  totalBytes: number;
  usedBytes: number;
  availableBytes: number;
  usagePercent: number;
  isRemovable: boolean;
}

export interface ProcessInfo {
  pid: number;
  name: string;
  cpuPercent: number;
  memoryBytes: number;
  memoryPercent: number;
  diskReadBytes: number;
  diskWriteBytes: number;
  status: string;
  exePath: string | null;
  isHighCpu: boolean;
  isHighMemory: boolean;
  isHighConsumption: boolean;
}

export interface SystemSnapshot {
  timestamp: number;
  hostName: string;
  osVersion: string;
  uptimeSeconds: number;
  cpu: CpuMetrics;
  memory: MemoryMetrics;
  drives: StorageDrive[];
  processCount: number;
  highConsumptionCount: number;
  topProcesses: ProcessInfo[];
}

export interface HistoryPoint {
  id: number;
  timestamp: number;
  cpuPercent: number;
  ramUsedBytes: number;
  ramTotalBytes: number;
  ramPercent: number;
  topProcessName: string | null;
  topProcessCpu: number | null;
  processCount: number;
}

export interface HistorySummary {
  points: HistoryPoint[];
  avgCpuPercent: number;
  maxCpuPercent: number;
  avgRamPercent: number;
  maxRamPercent: number;
  sampleCount: number;
}

export type RecommendationSeverity = "critical" | "warning" | "info" | "optimal";

export type RecommendationCategory =
  | "cpu"
  | "memory"
  | "storage"
  | "processes"
  | "system";

export interface OptimizationRecommendation {
  id: string;
  severity: RecommendationSeverity;
  category: RecommendationCategory;
  title: string;
  description: string;
  impact: string;
  suggestedActions: string[];
  relatedProcess: string | null;
}

export interface AppSettings {
  samplingIntervalSecs: number;
  retentionHours: number;
  cpuHighThresholdPercent: number;
  memoryHighThresholdMb: number;
  diskWarningThresholdPercent: number;
}

export type NavTab =
  | "dashboard"
  | "processes"
  | "storage"
  | "history"
  | "recommendations"
  | "settings";
