import { WEEKDAYS } from "../lib";
import type { AvailabilityWindowDto, Weekday } from "../types";

interface AvailabilityEditorProps {
  windows: AvailabilityWindowDto[] | null | undefined;
  onChange: (windows: AvailabilityWindowDto[] | null) => void;
}

export function AvailabilityEditor({ windows, onChange }: AvailabilityEditorProps) {
  if (!windows) {
    return (
      <div className="availability-editor">
        <span className="muted">Sin restricción declarada</span>
        <button
          type="button"
          className="ghost-button small"
          onClick={() =>
            onChange([{ weekday: "Monday", start: "08:00", end: "16:40" }])
          }
        >
          Restringir disponibilidad
        </button>
      </div>
    );
  }

  const update = (index: number, patch: Partial<AvailabilityWindowDto>) => {
    onChange(windows.map((window, current) => (current === index ? { ...window, ...patch } : window)));
  };

  return (
    <div className="availability-editor">
      <div className="inline-heading">
        <span className="mini-label">Disponibilidad</span>
        <div className="button-row">
          <button
            type="button"
            className="ghost-button small"
            onClick={() =>
              onChange([...windows, { weekday: "Monday", start: "08:00", end: "16:40" }])
            }
          >
            + Ventana
          </button>
          <button type="button" className="ghost-button small" onClick={() => onChange(null)}>
            Sin restricción
          </button>
        </div>
      </div>

      {windows.length === 0 ? (
        <p className="muted">Sin ventanas: el recurso no estaría disponible.</p>
      ) : (
        <div className="availability-rows">
          {windows.map((window, index) => (
            <div className="availability-row" key={index}>
              <select
                value={window.weekday}
                onChange={(event) =>
                  update(index, { weekday: event.target.value as Weekday })
                }
              >
                {WEEKDAYS.map((day) => (
                  <option key={day.value} value={day.value}>
                    {day.label}
                  </option>
                ))}
              </select>
              <input
                type="time"
                value={window.start}
                onChange={(event) => update(index, { start: event.target.value })}
              />
              <input
                type="time"
                value={window.end}
                onChange={(event) => update(index, { end: event.target.value })}
              />
              <button
                type="button"
                className="icon-button"
                aria-label="Eliminar ventana"
                onClick={() => onChange(windows.filter((_, current) => current !== index))}
              >
                ×
              </button>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
