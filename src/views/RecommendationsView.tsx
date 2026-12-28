import {
  AlertCircle,
  AlertTriangle,
  CheckCircle2,
  Info,
  RefreshCw,
} from "lucide-react";
import type {
  OptimizationRecommendation,
  RecommendationSeverity,
} from "../types/telemetry";

interface RecommendationsViewProps {
  recommendations: OptimizationRecommendation[];
  loading: boolean;
  onRefresh: () => void;
}

const SEVERITY_META: Record<
  RecommendationSeverity,
  { label: string; badgeClass: string; Icon: typeof Info }
> = {
  critical: { label: "Crítico", badgeClass: "badge-crit", Icon: AlertCircle },
  warning: {
    label: "Advertencia",
    badgeClass: "badge-warn",
    Icon: AlertTriangle,
  },
  info: { label: "Informativo", badgeClass: "badge-info", Icon: Info },
  optimal: { label: "Óptimo", badgeClass: "badge-ok", Icon: CheckCircle2 },
};

export function RecommendationsView({
  recommendations,
  loading,
  onRefresh,
}: RecommendationsViewProps) {
  return (
    <>
      <div className="page-header">
        <div>
          <h1 className="page-title">Recomendaciones de Optimización</h1>
          <p className="page-subtitle">
            Diagnóstico informativo generado en Rust a partir del estado real de
            CPU, memoria, almacenamiento y procesos
          </p>
        </div>

        <button
          type="button"
          className="btn btn-primary"
          onClick={onRefresh}
          disabled={loading}
        >
          <RefreshCw size={15} />
          {loading ? "Analizando..." : "Reanalizar sistema"}
        </button>
      </div>

      <div className="rec-list">
        {recommendations.map((rec) => {
          const meta = SEVERITY_META[rec.severity];
          const Icon = meta.Icon;
          return (
            <article key={rec.id} className={`rec-card ${rec.severity}`}>
              <div className="card-header">
                <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
                  <Icon size={18} />
                  <strong style={{ fontSize: "1rem" }}>{rec.title}</strong>
                </div>
                <div style={{ display: "flex", gap: 8, alignItems: "center" }}>
                  {rec.relatedProcess && (
                    <span className="badge badge-info">
                      Proceso: {rec.relatedProcess}
                    </span>
                  )}
                  <span className={`badge ${meta.badgeClass}`}>
                    {meta.label}
                  </span>
                </div>
              </div>

              <p style={{ margin: 0, fontSize: "0.9rem" }}>{rec.description}</p>
              <p
                style={{
                  margin: 0,
                  fontSize: "0.84rem",
                  color: "var(--text-secondary)",
                }}
              >
                <strong>Impacto:</strong> {rec.impact}
              </p>

              {rec.suggestedActions.length > 0 && (
                <div>
                  <div
                    style={{
                      fontSize: "0.82rem",
                      fontWeight: 600,
                      marginBottom: 4,
                      color: "var(--text-secondary)",
                    }}
                  >
                    Acciones sugeridas:
                  </div>
                  <ul className="rec-actions">
                    {rec.suggestedActions.map((action, idx) => (
                      <li key={idx}>{action}</li>
                    ))}
                  </ul>
                </div>
              )}
            </article>
          );
        })}
      </div>
    </>
  );
}
