import type { DayPatternDto, PauseDto } from "../../types";

interface BasePatternEditorProps {
  pattern: DayPatternDto;
  onChange: (pattern: DayPatternDto) => void;
}

export function BasePatternEditor({ pattern, onChange }: BasePatternEditorProps) {
  return (
    <div className="calendar-pattern">
      <div className="pattern-row two">
        <label className="compact-field">
          <span>Inicio</span>
          <input
            type="time"
            value={pattern.start}
            onChange={(event) => onChange({ ...pattern, start: event.target.value })}
          />
        </label>
        <label className="compact-field">
          <span>Fin</span>
          <input
            type="time"
            value={pattern.end}
            onChange={(event) => onChange({ ...pattern, end: event.target.value })}
          />
        </label>
      </div>

      <div className="pattern-row three">
        <label className="compact-field">
          <span>Período</span>
          <div className="input-unit">
            <input
              type="number"
              min={1}
              value={pattern.periodMinutes}
              onChange={(event) =>
                onChange({ ...pattern, periodMinutes: Number(event.target.value) })
              }
            />
            <span aria-hidden="true">min</span>
          </div>
        </label>
        <label className="compact-field">
          <span title="Períodos por grupo">Períodos/grupo</span>
          <input
            type="number"
            min={1}
            value={pattern.groupSize}
            onChange={(event) =>
              onChange({ ...pattern, groupSize: Number(event.target.value) })
            }
          />
        </label>
        <label className="compact-field">
          <span>Almuerzo</span>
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
            <option value="requiredFrom6Hours">Desde 6 h</option>
            <option value="optional">Opcional</option>
          </select>
        </label>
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
    <div className="pause-table">
      <div className="config-subhead">
        <span className="config-label">Pausas</span>
        <button
          type="button"
          className="config-action"
          onClick={() => onChange([...pauses, { kind: "break", minutes: 20 }])}
        >
          + Pausa
        </button>
      </div>

      {pauses.length === 0 ? (
        <p className="config-empty">Sin pausas configuradas.</p>
      ) : (
        <div className="config-table">
          <div className="config-table-head pause-table-grid">
            <span>Tipo</span>
            <span>Min</span>
            <span>Ventana de inicio</span>
            <span />
          </div>
          {pauses.map((pause, index) => {
            const hasOtherLunch = pauses.some(
              (other, current) => current !== index && other.kind === "eatingBreak",
            );
            return (
              <div
                className={
                  pause.kind === "eatingBreak"
                    ? "config-table-row pause-table-grid pause-row-compact lunch"
                    : "config-table-row pause-table-grid pause-row-compact"
                }
                key={index}
              >
                <select
                  aria-label={`Tipo de pausa ${index + 1}`}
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
                  <option value="break">Descanso</option>
                  <option
                    value="eatingBreak"
                    disabled={hasOtherLunch && pause.kind !== "eatingBreak"}
                  >
                    Almuerzo
                  </option>
                </select>
                <input
                  aria-label={`Duración de pausa ${index + 1} en minutos`}
                  type="number"
                  min={1}
                  value={pause.minutes}
                  onChange={(event) =>
                    update(index, { minutes: Number(event.target.value) })
                  }
                />
                {pause.kind === "eatingBreak" ? (
                  <div className="pause-window-times">
                    <input
                      aria-label="Inicio de la ventana de almuerzo"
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
                    <span aria-hidden="true">–</span>
                    <input
                      aria-label="Fin de la ventana de almuerzo"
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
                  </div>
                ) : (
                  <span className="pause-window-none" aria-hidden="true">
                    —
                  </span>
                )}
                <button
                  type="button"
                  className="config-remove"
                  aria-label="Eliminar pausa"
                  onClick={() =>
                    onChange(pauses.filter((_, current) => current !== index))
                  }
                >
                  ×
                </button>
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
}
