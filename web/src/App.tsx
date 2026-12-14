import { useEffect, useState } from "react";
import { fetchGrid } from "./api/client";
import { Controls } from "./components/Controls";
import { GridTimeline } from "./components/GridTimeline";
import { MetricsPanel } from "./components/MetricsPanel";
import type { GridResponse, Scenario } from "./types";

const ULSA: Scenario = {
  start: "08:00",
  end: "16:40",
  periodMinutes: 50,
  groupSize: 2,
  pauses: [
    { kind: "break", minutes: 20 },
    { kind: "eatingBreak", minutes: 80 },
    { kind: "break", minutes: 20 },
  ],
};

export function App() {
  const [scenario, setScenario] = useState<Scenario>(ULSA);
  const [snapshot, setSnapshot] = useState<GridResponse | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);

  useEffect(() => {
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

  return (
    <main className="app">
      <header className="app-header">
        <div>
          <p className="eyebrow">Timetabling</p>
          <h1>Explorador de grilla</h1>
          <p className="subtitle">
            Variá la plantilla de la jornada y observá cómo cambia su estructura.
          </p>
        </div>
        <button className="ghost-button" onClick={() => setScenario(ULSA)}>
          Restablecer ULSA
        </button>
      </header>

      <div className="workspace">
        <aside className="panel controls-panel">
          <Controls
            scenario={scenario}
            onChange={setScenario}
            onReset={() => setScenario(ULSA)}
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
    </main>
  );
}
