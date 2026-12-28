import { useMemo, useState } from "react";
import { formatTimestamp } from "../utils/formatters";

export interface ChartPoint {
  timestamp: number;
  cpuPercent: number;
  ramPercent: number;
}

interface UsageChartProps {
  points: ChartPoint[];
  height?: number;
  emptyLabel?: string;
}

export function UsageChart({
  points,
  height = 220,
  emptyLabel = "Esperando suficientes muestras para graficar...",
}: UsageChartProps) {
  const [hoverIdx, setHoverIdx] = useState<number | null>(null);

  const width = 720;
  const padLeft = 38;
  const padRight = 14;
  const padTop = 14;
  const padBottom = 26;
  const plotW = width - padLeft - padRight;
  const plotH = height - padTop - padBottom;

  const { cpuPath, ramPath, coords } = useMemo(() => {
    if (points.length === 0) {
      return { cpuPath: "", ramPath: "", coords: [] as { x: number; cpuY: number; ramY: number }[] };
    }

    const mapped = points.map((p, idx) => {
      const ratio = points.length === 1 ? 0.5 : idx / (points.length - 1);
      const x = padLeft + ratio * plotW;
      const cpuY = padTop + plotH - (Math.min(100, Math.max(0, p.cpuPercent)) / 100) * plotH;
      const ramY = padTop + plotH - (Math.min(100, Math.max(0, p.ramPercent)) / 100) * plotH;
      return { x, cpuY, ramY };
    });

    const toLine = (key: "cpuY" | "ramY") =>
      mapped
        .map((pt, i) => `${i === 0 ? "M" : "L"}${pt.x.toFixed(1)},${pt[key].toFixed(1)}`)
        .join(" ");

    return {
      cpuPath: toLine("cpuY"),
      ramPath: toLine("ramY"),
      coords: mapped,
    };
  }, [points, plotW, plotH]);

  if (points.length < 2) {
    return (
      <div
        style={{
          height,
          display: "grid",
          placeItems: "center",
          color: "var(--text-muted)",
          fontSize: "0.86rem",
          border: "1px dashed var(--border)",
          borderRadius: 10,
        }}
      >
        {emptyLabel}
      </div>
    );
  }

  const activePoint = hoverIdx !== null ? points[hoverIdx] : null;
  const activeCoord = hoverIdx !== null ? coords[hoverIdx] : null;

  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 8 }}>
      <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", fontSize: "0.78rem" }}>
        <div style={{ display: "flex", gap: 16 }}>
          <span style={{ color: "#38bdf8" }}>● CPU (%)</span>
          <span style={{ color: "#818cf8" }}>● RAM (%)</span>
        </div>
        {activePoint ? (
          <span style={{ color: "var(--text-secondary)" }}>
            {formatTimestamp(activePoint.timestamp)} — CPU:{" "}
            <strong>{activePoint.cpuPercent.toFixed(1)}%</strong> | RAM:{" "}
            <strong>{activePoint.ramPercent.toFixed(1)}%</strong>
          </span>
        ) : (
          <span style={{ color: "var(--text-muted)" }}>
            Pasa el cursor sobre la gráfica para inspeccionar valores
          </span>
        )}
      </div>

      <svg
        viewBox={`0 0 ${width} ${height}`}
        style={{ width: "100%", height: "auto", display: "block" }}
        onMouseLeave={() => setHoverIdx(null)}
      >
        {[0, 25, 50, 75, 100].map((tick) => {
          const y = padTop + plotH - (tick / 100) * plotH;
          return (
            <g key={tick}>
              <line
                x1={padLeft}
                y1={y}
                x2={width - padRight}
                y2={y}
                stroke="#1e293b"
                strokeDasharray="3 3"
              />
              <text
                x={padLeft - 6}
                y={y + 4}
                textAnchor="end"
                fill="#64748b"
                fontSize="10"
              >
                {tick}%
              </text>
            </g>
          );
        })}

        <path d={ramPath} fill="none" stroke="#818cf8" strokeWidth="2.2" />
        <path d={cpuPath} fill="none" stroke="#38bdf8" strokeWidth="2.4" />

        {activeCoord && (
          <g>
            <line
              x1={activeCoord.x}
              y1={padTop}
              x2={activeCoord.x}
              y2={padTop + plotH}
              stroke="#475569"
              strokeWidth="1"
            />
            <circle cx={activeCoord.x} cy={activeCoord.cpuY} r="4" fill="#38bdf8" />
            <circle cx={activeCoord.x} cy={activeCoord.ramY} r="4" fill="#818cf8" />
          </g>
        )}

        {coords.map((c, idx) => {
          const sliceWidth = plotW / coords.length;
          return (
            <rect
              key={idx}
              x={c.x - sliceWidth / 2}
              y={padTop}
              width={Math.max(sliceWidth, 6)}
              height={plotH}
              fill="transparent"
              onMouseEnter={() => setHoverIdx(idx)}
            />
          );
        })}

        <text x={padLeft} y={height - 6} fill="#64748b" fontSize="10">
          {formatTimestamp(points[0].timestamp)}
        </text>
        <text
          x={width - padRight}
          y={height - 6}
          textAnchor="end"
          fill="#64748b"
          fontSize="10"
        >
          {formatTimestamp(points[points.length - 1].timestamp)}
        </text>
      </svg>
    </div>
  );
}
