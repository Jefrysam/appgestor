import { useCallback, useEffect, useState } from "react";
import { Sidebar } from "./components/Sidebar";
import type { ChartPoint } from "./components/UsageChart";
import { tauriApi } from "./services/tauriApi";
import type {
  AppSettings,
  HistorySummary,
  NavTab,
  OptimizationRecommendation,
  ProcessInfo,
  SystemSnapshot,
} from "./types/telemetry";
import { DashboardView } from "./views/DashboardView";
import { HistoryView } from "./views/HistoryView";
import { ProcessesView } from "./views/ProcessesView";
import { RecommendationsView } from "./views/RecommendationsView";
import { SettingsView } from "./views/SettingsView";
import { StorageView } from "./views/StorageView";

const DEFAULT_SETTINGS: AppSettings = {
  samplingIntervalSecs: 3,
  retentionHours: 24,
  cpuHighThresholdPercent: 15,
  memoryHighThresholdMb: 512,
  diskWarningThresholdPercent: 85,
};

export function App() {
  const [activeTab, setActiveTab] = useState<NavTab>("dashboard");
  const [snapshot, setSnapshot] = useState<SystemSnapshot | null>(null);
  const [liveTrend, setLiveTrend] = useState<ChartPoint[]>([]);
  const [processes, setProcesses] = useState<ProcessInfo[]>([]);
  const [history, setHistory] = useState<HistorySummary | null>(null);
  const [historyHours, setHistoryHours] = useState<number>(1);
  const [recommendations, setRecommendations] = useState<
    OptimizationRecommendation[]
  >([]);
  const [settings, setSettings] = useState<AppSettings>(DEFAULT_SETTINGS);
  const [loadingTab, setLoadingTab] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const pushTrendPoint = useCallback((snap: SystemSnapshot) => {
    setLiveTrend((prev) => {
      const next = [
        ...prev,
        {
          timestamp: snap.timestamp,
          cpuPercent: snap.cpu.globalUsagePercent,
          ramPercent: snap.memory.usagePercent,
        },
      ];
      return next.slice(-24);
    });
  }, []);

  useEffect(() => {
    let unlisten: (() => void) | undefined;

    async function bootstrap() {
      try {
        const [initialSnap, loadedSettings] = await Promise.all([
          tauriApi.getSystemSnapshot(),
          tauriApi.getSettings(),
        ]);
        setSnapshot(initialSnap);
        pushTrendPoint(initialSnap);
        setSettings(loadedSettings);

        unlisten = await tauriApi.onTelemetryUpdated((nextSnap) => {
          setSnapshot(nextSnap);
          pushTrendPoint(nextSnap);
        });
      } catch (err) {
        setError(String(err));
      }
    }

    bootstrap();
    return () => {
      if (unlisten) unlisten();
    };
  }, [pushTrendPoint]);

  const loadProcesses = useCallback(async () => {
    setLoadingTab(true);
    try {
      const list = await tauriApi.getProcesses();
      setProcesses(list);
      setError(null);
    } catch (err) {
      setError(String(err));
    } finally {
      setLoadingTab(false);
    }
  }, []);

  const loadHistory = useCallback(async (hours: number) => {
    setLoadingTab(true);
    try {
      const summary = await tauriApi.getHistory(hours);
      setHistory(summary);
      setError(null);
    } catch (err) {
      setError(String(err));
    } finally {
      setLoadingTab(false);
    }
  }, []);

  const loadRecommendations = useCallback(async () => {
    setLoadingTab(true);
    try {
      const recs = await tauriApi.getRecommendations();
      setRecommendations(recs);
      setError(null);
    } catch (err) {
      setError(String(err));
    } finally {
      setLoadingTab(false);
    }
  }, []);

  const refreshStorage = useCallback(async () => {
    try {
      const drives = await tauriApi.getStorageInfo();
      setSnapshot((prev) => (prev ? { ...prev, drives } : prev));
    } catch (err) {
      setError(String(err));
    }
  }, []);

  useEffect(() => {
    if (activeTab === "processes") loadProcesses();
    if (activeTab === "history") loadHistory(historyHours);
    if (activeTab === "recommendations") loadRecommendations();
  }, [activeTab, historyHours, loadProcesses, loadHistory, loadRecommendations]);

  const handleSaveSettings = async (next: AppSettings) => {
    const saved = await tauriApi.updateSettings(next);
    setSettings(saved);
  };

  const handleClearHistory = async () => {
    const deleted = await tauriApi.clearHistory();
    await loadHistory(historyHours);
    return deleted;
  };

  return (
    <div className="app-shell">
      <Sidebar
        activeTab={activeTab}
        onSelectTab={setActiveTab}
        hostName={snapshot?.hostName}
        osVersion={snapshot?.osVersion}
        uptimeSeconds={snapshot?.uptimeSeconds}
        highProcessCount={snapshot?.highConsumptionCount ?? 0}
      />

      <main className="main-content">
        {error && <div className="banner-error">{error}</div>}

        {activeTab === "dashboard" && (
          <DashboardView
            snapshot={snapshot}
            liveTrend={liveTrend}
            onNavigateProcesses={() => setActiveTab("processes")}
          />
        )}

        {activeTab === "processes" && (
          <ProcessesView
            processes={processes}
            loading={loadingTab}
            onRefresh={loadProcesses}
          />
        )}

        {activeTab === "storage" && (
          <StorageView
            drives={snapshot?.drives ?? []}
            warningThreshold={settings.diskWarningThresholdPercent}
            onRefresh={refreshStorage}
          />
        )}

        {activeTab === "history" && (
          <HistoryView
            history={history}
            hours={historyHours}
            loading={loadingTab}
            onChangeHours={setHistoryHours}
            onRefresh={() => loadHistory(historyHours)}
          />
        )}

        {activeTab === "recommendations" && (
          <RecommendationsView
            recommendations={recommendations}
            loading={loadingTab}
            onRefresh={loadRecommendations}
          />
        )}

        {activeTab === "settings" && (
          <SettingsView
            settings={settings}
            onSave={handleSaveSettings}
            onClearHistory={handleClearHistory}
          />
        )}
      </main>
    </div>
  );
}
