import {
  Activity,
  Cpu,
  HardDrive,
  History,
  Lightbulb,
  ListChecks,
  Settings,
} from "lucide-react";
import type { NavTab } from "../types/telemetry";
import { formatUptime } from "../utils/formatters";

interface SidebarProps {
  activeTab: NavTab;
  onSelectTab: (tab: NavTab) => void;
  hostName?: string;
  osVersion?: string;
  uptimeSeconds?: number;
  highProcessCount: number;
}

const NAV_ITEMS: { id: NavTab; label: string; icon: typeof Cpu }[] = [
  { id: "dashboard", label: "Resumen", icon: Activity },
  { id: "processes", label: "Procesos", icon: ListChecks },
  { id: "storage", label: "Almacenamiento", icon: HardDrive },
  { id: "history", label: "Historial", icon: History },
  { id: "recommendations", label: "Recomendaciones", icon: Lightbulb },
  { id: "settings", label: "Configuración", icon: Settings },
];

export function Sidebar({
  activeTab,
  onSelectTab,
  hostName,
  osVersion,
  uptimeSeconds,
  highProcessCount,
}: SidebarProps) {
  return (
    <aside className="sidebar">
      <div className="brand">
        <div className="brand-icon">
          <Cpu size={20} />
        </div>
        <div>
          <div className="brand-title">ResourceWatch</div>
          <div className="brand-subtitle">Monitorización Windows</div>
        </div>
      </div>

      <nav className="nav-list">
        {NAV_ITEMS.map((item) => {
          const Icon = item.icon;
          const isActive = activeTab === item.id;
          return (
            <button
              key={item.id}
              type="button"
              className={`nav-item ${isActive ? "active" : ""}`}
              onClick={() => onSelectTab(item.id)}
            >
              <Icon size={17} />
              <span>{item.label}</span>
              {item.id === "processes" && highProcessCount > 0 && (
                <span className="nav-badge">{highProcessCount}</span>
              )}
            </button>
          );
        })}
      </nav>

      <div className="sidebar-footer">
        <strong>{hostName ?? "Conectando..."}</strong>
        <span>{osVersion ?? "Windows"}</span>
        <span>
          Tiempo activo:{" "}
          {uptimeSeconds !== undefined ? formatUptime(uptimeSeconds) : "—"}
        </span>
      </div>
    </aside>
  );
}
