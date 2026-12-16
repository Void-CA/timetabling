import { WEEKDAYS } from "../../lib";
import type { DayPatternDto, PauseDto, Weekday } from "../../types";

interface PatternEditorProps {
  name: string;
  pattern: DayPatternDto;
  assignedDays: Weekday[];
  canDelete: boolean;
  onChange: (pattern: DayPatternDto) => void;
  onToggleDay: (weekday: Weekday) => void;
  onDelete: () => void;
}

export function PatternEditor({
  name,
  pattern,
  assignedDays,
  canDelete,
  onChange,
  onToggleDay,
  onDelete,
}: PatternEditorProps) {
  return (
    <div className="detail-form pattern-detail">
      <div className="detail-heading">
        <div>
          <h3>{name}</h3>
          <p className="detail-meta">
            {assignedDays.length > 0
              ? `En uso por ${assignedDays.length} día${assignedDays.length === 1 ? "" : "s"}`
              : "Patrón sin días asignados"}
          </p>
        </div>
        <button
          type="button"
          className="danger-button"
          disabled={!canDelete}
          title={
            assignedDays.length > 0
              ? "Quitá los días asignados antes de eliminar este patrón"
              : undefined
          }
          onClick={onDelete}
        >
          Eliminar
        </button>
      </div>

      <div className="field-grid">
        <label className="field">
          <span>Inicio</span>
          <input
            type="time"
            value={pattern.start}
            onChange={(event) => onChange({ ...pattern, start: event.target.value })}
          />
        </label>
        <label className="field">
          <span>Fin</span>
          <input
            type="time"
            value={pattern.end}
            onChange={(event) => onChange({ ...pattern, end: event.target.value })}
          />
        </label>
        <label className="field">
          <span>Período (min)</span>
          <input
            type="number"
            min={1}
            value={pattern.periodMinutes}
            onChange={(event) =>
              onChange({ ...pattern, periodMinutes: Number(event.target.value) })
            }
          />
        </label>
        <label className="field">
          <span>Períodos por grupo</span>
          <input
            type="number"
            min={1}
            value={pattern.groupSize}
            onChange={(event) =>
              onChange({ ...pattern, groupSize: Number(event.target.value) })
            }
          />
        </label>
      </div>

      <label className="field">
        <span>Política de almuerzo</span>
        <select
          value={pattern.lunchPolicy}
          onChange={(event) =>
            onChange({
              ...pattern,
              lunchPolicy: event.target.value as DayPatternDto["lunchPolicy"],
            })
          }
        >
          <option value="always">Siempre</option>
          <option value="requiredFrom6Hours">Desde 6 horas</option>
          <option value="optional">Opcional</option>
        </select>
      </label>

      <div className="detail-block">
        <span className="mini-label">Días de aplicación</span>
        <div className="day-toggle-list">
          {WEEKDAYS.map((day) => {
            const active = assignedDays.includes(day.value);
            return (
              <button
                key={day.value}
                type="button"
                role="checkbox"
                aria-checked={active}
                className={active ? "day-toggle active" : "day-toggle"}
                onClick={() => onToggleDay(day.value)}
              >
                <span aria-hidden="true">{active ? "✓" : ""}</span>
                {day.label}
              </button>
            );
          })}
        </div>
        <p className="muted">
          Un día solo puede usar un patrón; al marcarlo se reasigna si estaba en otro.
        </p>
      </div>

      <PatternPauses
        pauses={pattern.pauses}
        onChange={(pauses) => onChange({ ...pattern, pauses })}
      />
    </div>
  );
}

function PatternPauses({
  pauses,
  onChange,
}: {
  pauses: PauseDto[];
  onChange: (pauses: PauseDto[]) => void;
}) {
  const update = (index: number, patch: Partial<PauseDto>) => {
    onChange(
      pauses.map((pause, current) => (current === index ? { ...pause, ...patch } : pause)),
    );
  };

  return (
    <div className="detail-block">
      <div className="inline-heading">
        <span className="mini-label">Pausas</span>
        <button
          type="button"
          className="ghost-button small"
          onClick={() => onChange([...pauses, { kind: "break", minutes: 20 }])}
        >
          + Pausa
        </button>
      </div>

      {pauses.length === 0 ? (
        <p className="muted">Sin pausas configuradas.</p>
      ) : (
        <div className="pause-editor-list">
          {pauses.map((pause, index) => (
            <div className="pause-row-editor" key={index}>
              <select
                value={pause.kind}
                onChange={(event) => {
                  const kind = event.target.value as PauseDto["kind"];
                  update(index, {
                    kind,
                    startWindow:
                      kind === "eatingBreak"
                        ? pause.startWindow ?? { earliest: "11:00", latest: "13:00" }
                        : undefined,
                  });
                }}
              >
                <option value="break">Break</option>
                <option value="eatingBreak">Almuerzo</option>
              </select>
              <input
                type="number"
                min={1}
                value={pause.minutes}
                onChange={(event) =>
                  update(index, { minutes: Number(event.target.value) })
                }
              />
              {pause.kind === "eatingBreak" ? (
                <>
                  <input
                    type="time"
                    value={pause.startWindow?.earliest ?? "11:00"}
                    onChange={(event) =>
                      update(index, {
                        startWindow: {
                          earliest: event.target.value,
                          latest: pause.startWindow?.latest ?? "13:00",
                        },
                      })
                    }
                  />
                  <input
                    type="time"
                    value={pause.startWindow?.latest ?? "13:00"}
                    onChange={(event) =>
                      update(index, {
                        startWindow: {
                          earliest: pause.startWindow?.earliest ?? "11:00",
                          latest: event.target.value,
                        },
                      })
                    }
                  />
                </>
              ) : (
                <>
                  <span />
                  <span />
                </>
              )}
              <button
                type="button"
                className="icon-button"
                aria-label="Eliminar pausa"
                onClick={() =>
                  onChange(pauses.filter((_, current) => current !== index))
                }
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
