import { RefreshCw } from "lucide-react";
import type { HistorySummary } from "../types/telemetry";
import { UsageChart } from "../components/UsageChart";
import { formatBytes, formatDateTime } from "../utils/formatters";

interface HistoryViewProps {
  history: HistorySummary | null;
  hours: number;
  loading: boolean;
  onChangeHours: (hours: number) => void;
  onRefresh: () => void;
}

const RANGES = [
  { label: "Última hora", hours: 1 },
  { label: "6 horas", hours: 6 },
  { label: "24 horas", hours: 24 },
  { label: "7 días", hours: 168 },
];

export function HistoryView({
  history,
  hours,
  loading,
  onChangeHours,
  onRefresh,
}: HistoryViewProps) {
  return (
    <>
      <div className="page-header">
        <div>
          <h1 className="page-title">Historial de Recursos</h1>
          <p className="page-subtitle">
            Métricas persistidas en SQLite para analizar tendencias de CPU y RAM
          </p>
        </div>

        <div className="toolbar">
          {RANGES.map((r) => (
            <button
              key={r.hours}
              type="button"
              className={`btn ${hours === r.hours ? "btn-primary" : ""}`}
              onClick={() => onChangeHours(r.hours)}
            >
              {r.label}
            </button>
          ))}
          <button
            type="button"
            className="btn"
            onClick={onRefresh}
            disabled={loading}
          >
            <RefreshCw size={15} />
            Actualizar
          </button>
        </div>
      </div>

      <div className="grid-4">
        <div className="card">
          <span className="card-title">CPU Promedio</span>
          <div className="kpi-value">
            {history ? `${history.avgCpuPercent.toFixed(1)}%` : "—"}
          </div>
          <span className="kpi-meta">
            Pico máximo: {history ? `${history.maxCpuPercent.toFixed(1)}%` : "—"}
          </span>
        </div>

        <div className="card">
          <span className="card-title">RAM Promedio</span>
          <div className="kpi-value">
            {history ? `${history.avgRamPercent.toFixed(1)}%` : "—"}
          </div>
          <span className="kpi-meta">
            Pico máximo: {history ? `${history.maxRamPercent.toFixed(1)}%` : "—"}
          </span>
        </div>

        <div className="card">
          <span className="card-title">Muestras Registradas</span>
          <div className="kpi-value">{history?.sampleCount ?? 0}</div>
          <span className="kpi-meta">Ventana de {hours} h</span>
        </div>

        <div className="card">
          <span className="card-title">Almacenamiento Local</span>
          <div className="kpi-value" style={{ fontSize: "1.3rem" }}>
            SQLite
          </div>
          <span className="kpi-meta">Persistencia automática en disco</span>
        </div>
      </div>

      <div className="card">
        <div className="card-header">
          <span className="card-title">Evolución Histórica (CPU % y RAM %)</span>
        </div>
        <UsageChart
          points={history?.points ?? []}
          height={260}
          emptyLabel="Aún no hay suficientes muestras históricas en este rango."
        />
      </div>

      <div className="table-wrap">
        <table>
          <thead>
            <tr>
              <th>Fecha y Hora</th>
              <th>CPU %</th>
              <th>RAM %</th>
              <th>RAM Usada</th>
              <th>Procesos</th>
              <th>Proceso Principal</th>
            </tr>
          </thead>
          <tbody>
            {(history?.points ?? [])
              .slice(-20)
              .reverse()
              .map((pt) => (
                <tr key={pt.id}>
                  <td>{formatDateTime(pt.timestamp)}</td>
                  <td>{pt.cpuPercent.toFixed(1)}%</td>
                  <td>{pt.ramPercent.toFixed(1)}%</td>
                  <td>{formatBytes(pt.ramUsedBytes)}</td>
                  <td>{pt.processCount}</td>
                  <td>
                    {pt.topProcessName
                      ? `${pt.topProcessName} (${(pt.topProcessCpu ?? 0).toFixed(1)}%)`
                      : "—"}
                  </td>
                </tr>
              ))}
            {(!history || history.points.length === 0) && (
              <tr>
                <td colSpan={6} style={{ textAlign: "center", color: "var(--text-muted)" }}>
                  Sin registros históricos en el rango seleccionado.
                </td>
              </tr>
            )}
          </tbody>
        </table>
      </div>
    </>
  );
}
