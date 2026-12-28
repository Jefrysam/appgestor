import { Activity, Cpu, HardDrive, Layers, MemoryStick } from "lucide-react";
import type { SystemSnapshot } from "../types/telemetry";
import {
  formatBytes,
  formatFrequency,
  getUsageTone,
} from "../utils/formatters";
import { ChartPoint, UsageChart } from "../components/UsageChart";

interface DashboardViewProps {
  snapshot: SystemSnapshot | null;
  liveTrend: ChartPoint[];
  onNavigateProcesses: () => void;
}

export function DashboardView({
  snapshot,
  liveTrend,
  onNavigateProcesses,
}: DashboardViewProps) {
  if (!snapshot) {
    return <div className="card">Cargando telemetría del sistema Windows...</div>;
  }

  const cpuTone = getUsageTone(snapshot.cpu.globalUsagePercent, 65, 85);
  const ramTone = getUsageTone(snapshot.memory.usagePercent, 75, 88);
  const primaryDrive = snapshot.drives[0];
  const driveTone = primaryDrive
    ? getUsageTone(primaryDrive.usagePercent, 80, 92)
    : "ok";

  return (
    <>
      <div className="page-header">
        <div>
          <h1 className="page-title">Resumen del Sistema</h1>
          <p className="page-subtitle">
            {snapshot.cpu.brand} • {snapshot.cpu.physicalCores} núcleos físicos /{" "}
            {snapshot.cpu.logicalCores} lógicos
          </p>
        </div>
      </div>

      <div className="grid-4">
        <div className="card">
          <div className="card-header">
            <span className="card-title">
              <Cpu size={16} /> Uso de CPU
            </span>
          </div>
          <div className={`kpi-value tone-${cpuTone}`}>
            {snapshot.cpu.globalUsagePercent.toFixed(1)}%
          </div>
          <div className="progress-track">
            <div
              className={`progress-fill bg-${cpuTone}`}
              style={{ width: `${snapshot.cpu.globalUsagePercent}%` }}
            />
          </div>
          <div className="kpi-meta">
            Frecuencia media: {formatFrequency(snapshot.cpu.averageFrequencyMhz)}
          </div>
        </div>

        <div className="card">
          <div className="card-header">
            <span className="card-title">
              <MemoryStick size={16} /> Memoria RAM
            </span>
          </div>
          <div className={`kpi-value tone-${ramTone}`}>
            {snapshot.memory.usagePercent.toFixed(1)}%
          </div>
          <div className="progress-track">
            <div
              className={`progress-fill bg-${ramTone}`}
              style={{ width: `${snapshot.memory.usagePercent}%` }}
            />
          </div>
          <div className="kpi-meta">
            {formatBytes(snapshot.memory.usedBytes)} /{" "}
            {formatBytes(snapshot.memory.totalBytes)}
          </div>
        </div>

        <div className="card">
          <div className="card-header">
            <span className="card-title">
              <Layers size={16} /> Procesos Activos
            </span>
          </div>
          <div className="kpi-value">{snapshot.processCount}</div>
          <div className="kpi-meta">
            {snapshot.highConsumptionCount > 0 ? (
              <span className="tone-warn">
                {snapshot.highConsumptionCount} con consumo elevado
              </span>
            ) : (
              <span className="tone-ok">Sin procesos por encima del umbral</span>
            )}
          </div>
        </div>

        <div className="card">
          <div className="card-header">
            <span className="card-title">
              <HardDrive size={16} /> Unidad Principal
            </span>
          </div>
          <div className={`kpi-value tone-${driveTone}`}>
            {primaryDrive ? `${primaryDrive.usagePercent.toFixed(1)}%` : "—"}
          </div>
          <div className="progress-track">
            <div
              className={`progress-fill bg-${driveTone}`}
              style={{ width: `${primaryDrive?.usagePercent ?? 0}%` }}
            />
          </div>
          <div className="kpi-meta">
            {primaryDrive
              ? `${primaryDrive.mountPoint} (${formatBytes(primaryDrive.availableBytes)} libres)`
              : "Sin unidades"}
          </div>
        </div>
      </div>

      <div className="grid-2">
        <div className="card">
          <div className="card-header">
            <span className="card-title">
              <Activity size={16} /> Tendencia en Tiempo Real
            </span>
          </div>
          <UsageChart
            points={liveTrend}
            height={210}
            emptyLabel="Recopilando muestras en tiempo real..."
          />
        </div>

        <div className="card">
          <div className="card-header">
            <span className="card-title">Procesos con Mayor Impacto</span>
            <button
              type="button"
              className="btn"
              onClick={onNavigateProcesses}
            >
              Ver todos
            </button>
          </div>
          <table>
            <thead>
              <tr>
                <th>Proceso</th>
                <th>PID</th>
                <th>CPU</th>
                <th>RAM</th>
              </tr>
            </thead>
            <tbody>
              {snapshot.topProcesses.slice(0, 6).map((proc) => (
                <tr
                  key={proc.pid}
                  className={proc.isHighConsumption ? "row-high" : ""}
                >
                  <td>
                    {proc.name}{" "}
                    {proc.isHighConsumption && (
                      <span className="badge badge-warn">Alto</span>
                    )}
                  </td>
                  <td>{proc.pid}</td>
                  <td>{proc.cpuPercent.toFixed(1)}%</td>
                  <td>{formatBytes(proc.memoryBytes)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </div>

      <div className="card">
        <div className="card-header">
          <span className="card-title">Carga por Núcleo Lógico</span>
          <span className="kpi-meta">
            {snapshot.cpu.cores.length} núcleos lógicos monitorizados
          </span>
        </div>
        <div className="cores-grid">
          {snapshot.cpu.cores.map((core) => {
            const tone = getUsageTone(core.usagePercent, 70, 90);
            return (
              <div key={core.id} className="core-box">
                <div className="core-top">
                  <span>{core.name}</span>
                  <strong className={`tone-${tone}`}>
                    {core.usagePercent.toFixed(0)}%
                  </strong>
                </div>
                <div className="progress-track">
                  <div
                    className={`progress-fill bg-${tone}`}
                    style={{ width: `${core.usagePercent}%` }}
                  />
                </div>
                <span className="kpi-meta" style={{ fontSize: "0.72rem" }}>
                  {formatFrequency(core.frequencyMhz)}
                </span>
              </div>
            );
          })}
        </div>
      </div>
    </>
  );
}
