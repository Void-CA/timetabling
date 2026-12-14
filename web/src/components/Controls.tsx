import type { Scenario } from "../types";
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

  return (
    <form className="controls" onSubmit={(event) => event.preventDefault()}>
      <div className="section-heading">
        <h2>Parámetros</h2>
        <button type="button" className="ghost-button small" onClick={onReset}>
          ULSA
        </button>
      </div>

      <div className="field-grid">
        <label className="field">
          <span>Inicio</span>
          <input
            type="time"
            value={scenario.start}
            onChange={(event) => update("start", event.target.value)}
          />
        </label>

        <label className="field">
          <span>Fin</span>
          <input
            type="time"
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
          <span>Group size</span>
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

      <PauseEditor
        pauses={scenario.pauses}
        onChange={(pauses) => update("pauses", pauses)}
      />
    </form>
  );
}
