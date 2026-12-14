import type { Pause, PauseKind } from "../types";

interface PauseEditorProps {
  pauses: Pause[];
  onChange: (pauses: Pause[]) => void;
}

export function PauseEditor({ pauses, onChange }: PauseEditorProps) {
  const update = (index: number, patch: Partial<Pause>) => {
    onChange(
      pauses.map((pause, current) =>
        current === index ? { ...pause, ...patch } : pause,
      ),
    );
  };

  const remove = (index: number) => {
    onChange(pauses.filter((_, current) => current !== index));
  };

  const add = () => {
    onChange([...pauses, { kind: "break", minutes: 20 }]);
  };

  const hasLunch = pauses.some((pause) => pause.kind === "eatingBreak");

  return (
    <section className="pause-section">
      <div className="section-heading">
        <h3>Pausas</h3>
        <button type="button" className="ghost-button small" onClick={add}>
          + Agregar
        </button>
      </div>

      {pauses.length === 0 ? (
        <p className="muted">Sin pausas configuradas.</p>
      ) : (
        <div className="pause-list">
          {pauses.map((pause, index) => (
            <div className="pause-row" key={`${pause.kind}-${index}`}>
              <select
                value={pause.kind}
                onChange={(event) =>
                  update(index, { kind: event.target.value as PauseKind })
                }
              >
                <option value="break">Break</option>
                <option
                  value="eatingBreak"
                  disabled={hasLunch && pause.kind !== "eatingBreak"}
                >
                  Eating break
                </option>
              </select>
              <input
                type="number"
                min={1}
                max={240}
                value={pause.minutes}
                onChange={(event) =>
                  update(index, { minutes: Number(event.target.value) })
                }
              />
              <button
                type="button"
                className="icon-button"
                aria-label="Eliminar pausa"
                onClick={() => remove(index)}
              >
                ×
              </button>
            </div>
          ))}
        </div>
      )}

      {hasLunch ? (
        <p className="muted">
          Solo puede haber un almuerzo. Su ventana se configura en Reglas.
        </p>
      ) : null}
    </section>
  );
}
