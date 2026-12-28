import { useMemo, useState } from "react";
import { AlertTriangle, RefreshCw, Search } from "lucide-react";
import type { ProcessInfo } from "../types/telemetry";
import { formatBytes } from "../utils/formatters";

interface ProcessesViewProps {
  processes: ProcessInfo[];
  loading: boolean;
  onRefresh: () => void;
}

type SortKey = "cpuPercent" | "memoryBytes" | "name" | "pid";

export function ProcessesView({
  processes,
  loading,
  onRefresh,
}: ProcessesViewProps) {
  const [query, setQuery] = useState("");
  const [onlyHigh, setOnlyHigh] = useState(false);
  const [sortKey, setSortKey] = useState<SortKey>("cpuPercent");
  const [sortAsc, setSortAsc] = useState(false);

  const highCount = useMemo(
    () => processes.filter((p) => p.isHighConsumption).length,
    [processes]
  );

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    return processes
      .filter((p) => {
        if (onlyHigh && !p.isHighConsumption) return false;
        if (!q) return true;
        return (
          p.name.toLowerCase().includes(q) || String(p.pid).includes(q)
        );
      })
      .sort((a, b) => {
        let cmp = 0;
        if (sortKey === "name") {
          cmp = a.name.localeCompare(b.name);
        } else {
          cmp = a[sortKey] - b[sortKey];
        }
        return sortAsc ? cmp : -cmp;
      });
  }, [processes, query, onlyHigh, sortKey, sortAsc]);

  const toggleSort = (key: SortKey) => {
    if (sortKey === key) {
      setSortAsc(!sortAsc);
    } else {
      setSortKey(key);
      setSortAsc(key === "name");
    }
  };

  return (
    <>
      <div className="page-header">
        <div>
          <h1 className="page-title">Procesos Activos</h1>
          <p className="page-subtitle">
            {processes.length} procesos detectados • {highCount} con consumo
            elevado según tus umbrales
          </p>
        </div>

        <div className="toolbar">
          <div style={{ position: "relative", display: "flex", alignItems: "center" }}>
            <Search
              size={15}
              style={{ position: "absolute", left: 10, color: "var(--text-muted)" }}
            />
            <input
              className="input"
              style={{ paddingLeft: 32, width: 220 }}
              placeholder="Buscar por nombre o PID..."
              value={query}
              onChange={(e) => setQuery(e.target.value)}
            />
          </div>

          <button
            type="button"
            className={`btn ${onlyHigh ? "btn-active" : ""}`}
            onClick={() => setOnlyHigh(!onlyHigh)}
          >
            <AlertTriangle size={15} />
            Solo consumo elevado ({highCount})
          </button>

          <button
            type="button"
            className="btn"
            onClick={onRefresh}
            disabled={loading}
          >
            <RefreshCw size={15} />
            {loading ? "Actualizando..." : "Actualizar"}
          </button>
        </div>
      </div>

      <div className="table-wrap">
        <table>
          <thead>
            <tr>
              <th onClick={() => toggleSort("name")}>
                Proceso {sortKey === "name" ? (sortAsc ? "▲" : "▼") : ""}
              </th>
              <th onClick={() => toggleSort("pid")}>
                PID {sortKey === "pid" ? (sortAsc ? "▲" : "▼") : ""}
              </th>
              <th onClick={() => toggleSort("cpuPercent")}>
                CPU % {sortKey === "cpuPercent" ? (sortAsc ? "▲" : "▼") : ""}
              </th>
              <th onClick={() => toggleSort("memoryBytes")}>
                Memoria RAM {sortKey === "memoryBytes" ? (sortAsc ? "▲" : "▼") : ""}
              </th>
              <th>Disco (L / E)</th>
              <th>Alertas</th>
            </tr>
          </thead>
          <tbody>
            {filtered.slice(0, 150).map((proc) => (
              <tr
                key={proc.pid}
                className={proc.isHighConsumption ? "row-high" : ""}
                title={proc.exePath ?? proc.name}
              >
                <td style={{ fontWeight: 500 }}>{proc.name}</td>
                <td style={{ color: "var(--text-secondary)" }}>{proc.pid}</td>
                <td>
                  <span
                    className={
                      proc.isHighCpu ? "tone-crit" : "tone-ok"
                    }
                    style={{ fontWeight: 600 }}
                  >
                    {proc.cpuPercent.toFixed(1)}%
                  </span>
                </td>
                <td>
                  {formatBytes(proc.memoryBytes)}{" "}
                  <span style={{ color: "var(--text-muted)", fontSize: "0.76rem" }}>
                    ({proc.memoryPercent.toFixed(1)}%)
                  </span>
                </td>
                <td style={{ color: "var(--text-secondary)" }}>
                  {formatBytes(proc.diskReadBytes)} / {formatBytes(proc.diskWriteBytes)}
                </td>
                <td>
                  <div style={{ display: "flex", gap: 6 }}>
                    {proc.isHighCpu && (
                      <span className="badge badge-crit">CPU Alto</span>
                    )}
                    {proc.isHighMemory && (
                      <span className="badge badge-warn">RAM Alta</span>
                    )}
                    {!proc.isHighConsumption && (
                      <span className="badge badge-ok">Normal</span>
                    )}
                  </div>
                </td>
              </tr>
            ))}
            {filtered.length === 0 && (
              <tr>
                <td colSpan={6} style={{ textAlign: "center", color: "var(--text-muted)" }}>
                  No hay procesos que coincidan con el filtro actual.
                </td>
              </tr>
            )}
          </tbody>
        </table>
      </div>
    </>
  );
}
