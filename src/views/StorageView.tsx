import { HardDrive, RefreshCw } from "lucide-react";
import type { StorageDrive } from "../types/telemetry";
import { formatBytes, getUsageTone } from "../utils/formatters";

interface StorageViewProps {
  drives: StorageDrive[];
  warningThreshold: number;
  onRefresh: () => void;
}

export function StorageView({
  drives,
  warningThreshold,
  onRefresh,
}: StorageViewProps) {
  return (
    <>
      <div className="page-header">
        <div>
          <h1 className="page-title">Almacenamiento</h1>
          <p className="page-subtitle">
            Unidades lógicas y volúmenes montados en Windows (umbral de aviso:{" "}
            {warningThreshold.toFixed(0)}%)
          </p>
        </div>

        <button type="button" className="btn" onClick={onRefresh}>
          <RefreshCw size={15} />
          Actualizar unidades
        </button>
      </div>

      <div className="grid-2">
        {drives.map((drive) => {
          const tone = getUsageTone(
            drive.usagePercent,
            warningThreshold,
            92
          );
          return (
            <div key={drive.mountPoint} className="card">
              <div className="card-header">
                <span className="card-title" style={{ color: "var(--text-primary)", fontSize: "1rem" }}>
                  <HardDrive size={18} /> {drive.mountPoint} — {drive.name}
                </span>
                <div style={{ display: "flex", gap: 6 }}>
                  <span className="badge badge-info">{drive.kind}</span>
                  <span className="badge badge-info">{drive.fileSystem || "FS"}</span>
                  {drive.isRemovable && (
                    <span className="badge badge-warn">Extraíble</span>
                  )}
                </div>
              </div>

              <div style={{ display: "flex", justifyContent: "space-between", alignItems: "baseline" }}>
                <span className={`kpi-value tone-${tone}`}>
                  {drive.usagePercent.toFixed(1)}%
                </span>
                <span className="kpi-meta">
                  {formatBytes(drive.usedBytes)} usados de{" "}
                  {formatBytes(drive.totalBytes)}
                </span>
              </div>

              <div className="progress-track">
                <div
                  className={`progress-fill bg-${tone}`}
                  style={{ width: `${drive.usagePercent}%` }}
                />
              </div>

              <div style={{ display: "flex", justifyContent: "space-between", fontSize: "0.82rem", color: "var(--text-secondary)" }}>
                <span>Espacio disponible: {formatBytes(drive.availableBytes)}</span>
                <span>
                  {tone === "crit"
                    ? "Estado crítico"
                    : tone === "warn"
                    ? "Espacio reducido"
                    : "Capacidad saludable"}
                </span>
              </div>
            </div>
          );
        })}
      </div>
    </>
  );
}
