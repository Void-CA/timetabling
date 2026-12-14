import type { LunchPolicy, Scenario, PauseStartWindow } from "../types";
import { PauseEditor } from "./PauseEditor";

interface ControlsProps {
  scenario: Scenario;
  onChange: (scenario: Scenario) => void;
  onReset: () => void;
}

export function Controls({ scenario, onChange, onReset }: ControlsProps) {
  const update = <K extends keyof Scenario>(key: K, value: Scenario[K]) => {
    onChange({ ...scenario, [key]: value });
  };

  const updateWindow = (key: keyof PauseStartWindow, value: string) => {
    onChange({
      ...scenario,
      lunchWindow: { ...scenario.lunchWindow, [key]: value },
    });
  };

  return (
    <form className="controls" onSubmit={(event) => event.preventDefault()}>
      <div className="section-heading">
        <h2>Parámetros</h2>
        <button type="button" className="ghost-button small" onClick={onReset}>
          Restablecer
        </button>
      </div>

      <div className="field-grid">
        <label className="field">
          <span>Inicio</span>
          <input
            type="time"
            required
            value={scenario.start}
            onChange={(event) => update("start", event.target.value)}
          />
        </label>

        <label className="field">
          <span>Fin</span>
          <input
            type="time"
            required
            value={scenario.end}
            onChange={(event) => update("end", event.target.value)}
          />
        </label>

        <label className="field">
          <span>Período (min)</span>
          <input
            type="number"
            min={1}
            max={240}
            value={scenario.periodMinutes}
            onChange={(event) =>
              update("periodMinutes", Number(event.target.value))
            }
          />
        </label>

        <label className="field">
          <span>Períodos / grupo</span>
          <input
            type="number"
            min={1}
            max={12}
            value={scenario.groupSize}
            onChange={(event) =>
              update("groupSize", Number(event.target.value))
            }
          />
        </label>
      </div>

      <p className="muted">
        La agrupación es preferida; una pausa con ventana puede partir un grupo.
      </p>

      <section className="rules-section">
        <div className="section-heading">
          <h3>Reglas</h3>
        </div>

        <label className="field">
          <span>Almuerzo</span>
          <select
            value={scenario.lunchPolicy}
            onChange={(event) =>
              update("lunchPolicy", event.target.value as LunchPolicy)
            }
          >
            <option value="always">Siempre</option>
            <option value="requiredFrom6Hours">Desde 6 h</option>
            <option value="optional">Opcional</option>
          </select>
        </label>

        <div className="field-grid">
          <label className="field">
            <span>Ventana desde</span>
            <input
              type="time"
              value={scenario.lunchWindow.earliest}
              onChange={(event) => updateWindow("earliest", event.target.value)}
            />
          </label>

          <label className="field">
            <span>Ventana hasta</span>
            <input
              type="time"
              value={scenario.lunchWindow.latest}
              onChange={(event) => updateWindow("latest", event.target.value)}
            />
          </label>
        </div>

        <p className="muted">
          El almuerzo debe iniciar dentro de esta ventana. Objetivo: 12:00.
        </p>
      </section>

      <PauseEditor
        pauses={scenario.pauses}
        onChange={(pauses) => update("pauses", pauses)}
      />
    </form>
  );
}
