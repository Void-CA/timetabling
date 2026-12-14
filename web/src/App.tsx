import { useEffect, useState } from "react";
import { fetchGrid, fetchPresets } from "./api/client";
import { Controls } from "./components/Controls";
import { GridTimeline } from "./components/GridTimeline";
import { MetricsPanel } from "./components/MetricsPanel";
import { toScenario, validateScenario } from "./lib/scenario";
import type { GridResponse, Preset, Scenario } from "./types";

export function App() {
  const [presets, setPresets] = useState<Preset[]>([]);
  const [scenario, setScenario] = useState<Scenario | null>(null);
  const [selectedPresetId, setSelectedPresetId] = useState<string | null>(null);
  const [snapshot, setSnapshot] = useState<GridResponse | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    const controller = new AbortController();

    fetchPresets(controller.signal)
      .then((items) => {
        if (items.length === 0) {
          setError("No hay presets disponibles.");
          return;
        }

        setPresets(items);
        setScenario(toScenario(items[0]));
        setSelectedPresetId(items[0].id);
      })
      .catch((cause: unknown) => {
        if (!controller.signal.aborted) {
          setError(
            cause instanceof Error ? cause.message : "Error cargando presets",
          );
        }
      });

    return () => controller.abort();
  }, []);

  useEffect(() => {
    if (!scenario) {
      return;
    }

    const validation = validateScenario(scenario);

    if (validation) {
      setError(validation);
      setSnapshot(null);
      setLoading(false);
      return;
    }

    const controller = new AbortController();
    const timer = window.setTimeout(() => {
      setLoading(true);

      fetchGrid(scenario, controller.signal)
        .then((data) => {
          setSnapshot(data);
          setError(null);
        })
        .catch((cause: unknown) => {
          if (!controller.signal.aborted) {
            setError(cause instanceof Error ? cause.message : "Error inesperado");
          }
        })
        .finally(() => {
          if (!controller.signal.aborted) {
            setLoading(false);
          }
        });
    }, 180);

    return () => {
      window.clearTimeout(timer);
      controller.abort();
    };
  }, [scenario]);

  const selectPreset = (preset: Preset) => {
    setScenario(toScenario(preset));
    setSelectedPresetId(preset.id);
    setError(null);
  };

  const reset = () => {
    const preset =
      presets.find((candidate) => candidate.id === selectedPresetId) ??
      presets[0];

    if (preset) {
      selectPreset(preset);
    }
  };

  return (
    <main className="app">
      <header className="app-header">
        <p className="eyebrow">Timetabling</p>
        <h1>Explorador de grilla</h1>
        <p className="subtitle">
          Ajustá la plantilla y observá la estructura del día.
        </p>

        {presets.length > 0 ? (
          <div className="preset-list" aria-label="Presets">
            {presets.map((preset) => (
              <button
                key={preset.id}
                type="button"
                className={
                  preset.id === selectedPresetId
                    ? "preset-button active"
                    : "preset-button"
                }
                onClick={() => selectPreset(preset)}
              >
                {preset.name}
              </button>
            ))}
          </div>
        ) : null}
      </header>

      {scenario ? (
        <div className="workspace">
          <aside className="panel controls-panel">
            <Controls
              scenario={scenario}
              onChange={setScenario}
              onReset={reset}
            />
          </aside>

          <section className="panel visualization-panel">
            {error ? (
              <div className="error-banner" role="alert">
                {error}
              </div>
            ) : null}

            {snapshot ? (
              <>
                <GridTimeline blocks={snapshot.blocks} />
                <MetricsPanel report={snapshot.report} />
              </>
            ) : (
              <div className="empty-state">
                {loading ? "Calculando grilla..." : "Esperando parámetros..."}
              </div>
            )}

            {loading && snapshot ? (
              <span className="loading-mark">Actualizando...</span>
            ) : null}
          </section>
        </div>
      ) : (
        <div className="panel empty-state">
          {error ?? "Cargando presets..."}
        </div>
      )}
    </main>
  );
}
