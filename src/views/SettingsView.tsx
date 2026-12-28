import { useEffect, useState } from "react";
import { Save, Trash2 } from "lucide-react";
import type { AppSettings } from "../types/telemetry";

interface SettingsViewProps {
  settings: AppSettings;
  onSave: (settings: AppSettings) => Promise<void>;
  onClearHistory: () => Promise<number>;
}

export function SettingsView({
  settings,
  onSave,
  onClearHistory,
}: SettingsViewProps) {
  const [form, setForm] = useState<AppSettings>(settings);
  const [saving, setSaving] = useState(false);
  const [message, setMessage] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    setForm(settings);
  }, [settings]);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setSaving(true);
    setMessage(null);
    setError(null);
    try {
      await onSave(form);
      setMessage("Configuración guardada en SQLite correctamente.");
    } catch (err) {
      setError(String(err));
    } finally {
      setSaving(false);
    }
  };

  const handleClear = async () => {
    setMessage(null);
    setError(null);
    try {
      const deleted = await onClearHistory();
      setMessage(`Se eliminaron ${deleted} registros del historial.`);
    } catch (err) {
      setError(String(err));
    }
  };

  return (
    <>
      <div className="page-header">
        <div>
          <h1 className="page-title">Configuración Local</h1>
          <p className="page-subtitle">
            Ajusta la frecuencia de muestreo, retención en SQLite y umbrales de
            detección de consumo elevado
          </p>
        </div>
      </div>

      {error && <div className="banner-error">{error}</div>}
      {message && <div className="banner-success">{message}</div>}

      <form className="card" onSubmit={handleSubmit}>
        <div className="form-grid">
          <div className="field">
            <label htmlFor="samplingInterval">
              Intervalo de muestreo (segundos)
            </label>
            <input
              id="samplingInterval"
              type="number"
              min={1}
              max={60}
              className="input"
              value={form.samplingIntervalSecs}
              onChange={(e) =>
                setForm({
                  ...form,
                  samplingIntervalSecs: Number(e.target.value),
                })
              }
            />
            <span className="field-hint">Entre 1 y 60 segundos.</span>
          </div>

          <div className="field">
            <label htmlFor="retentionHours">
              Retención de historial (horas)
            </label>
            <input
              id="retentionHours"
              type="number"
              min={1}
              max={720}
              className="input"
              value={form.retentionHours}
              onChange={(e) =>
                setForm({ ...form, retentionHours: Number(e.target.value) })
              }
            />
            <span className="field-hint">Entre 1 y 720 horas (30 días).</span>
          </div>

          <div className="field">
            <label htmlFor="cpuThreshold">
              Umbral de CPU elevado por proceso (%)
            </label>
            <input
              id="cpuThreshold"
              type="number"
              min={1}
              max={100}
              step={0.5}
              className="input"
              value={form.cpuHighThresholdPercent}
              onChange={(e) =>
                setForm({
                  ...form,
                  cpuHighThresholdPercent: Number(e.target.value),
                })
              }
            />
            <span className="field-hint">
              Procesos que superen este porcentaje se marcarán como consumo elevado.
            </span>
          </div>

          <div className="field">
            <label htmlFor="memThreshold">
              Umbral de RAM elevada por proceso (MB)
            </label>
            <input
              id="memThreshold"
              type="number"
              min={64}
              max={65536}
              step={64}
              className="input"
              value={form.memoryHighThresholdMb}
              onChange={(e) =>
                setForm({
                  ...form,
                  memoryHighThresholdMb: Number(e.target.value),
                })
              }
            />
            <span className="field-hint">
              Ejemplo: 512 MB o 1024 MB según la RAM total del equipo.
            </span>
          </div>

          <div className="field">
            <label htmlFor="diskThreshold">
              Umbral de aviso en almacenamiento (%)
            </label>
            <input
              id="diskThreshold"
              type="number"
              min={50}
              max={99}
              step={1}
              className="input"
              value={form.diskWarningThresholdPercent}
              onChange={(e) =>
                setForm({
                  ...form,
                  diskWarningThresholdPercent: Number(e.target.value),
                })
              }
            />
            <span className="field-hint">
              Genera recomendaciones preventivas al superar este porcentaje.
            </span>
          </div>
        </div>

        <div className="toolbar" style={{ marginTop: 8 }}>
          <button type="submit" className="btn btn-primary" disabled={saving}>
            <Save size={15} />
            {saving ? "Guardando..." : "Guardar configuración"}
          </button>

          <button type="button" className="btn btn-danger" onClick={handleClear}>
            <Trash2 size={15} />
            Vaciar historial SQLite
          </button>
        </div>
      </form>
    </>
  );
}
