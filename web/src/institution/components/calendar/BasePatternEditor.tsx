import type { DayPatternDto, PauseDto } from "../../types";

interface BasePatternEditorProps {
  pattern: DayPatternDto;
  onChange: (pattern: DayPatternDto) => void;
}

export function BasePatternEditor({ pattern, onChange }: BasePatternEditorProps) {
  return (
    <div className="detail-form pattern-detail">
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
    <div className="detail-block pause-editor">
      <div className="inline-heading">
        <div>
          <span className="mini-label">Pausas de la jornada</span>
          <p className="muted pause-editor-hint">
            Recesos y almuerzo que se insertan entre los períodos académicos.
          </p>
        </div>
        <button
          type="button"
          className="add-button small"
          onClick={() => onChange([...pauses, { kind: "break", minutes: 20 }])}
        >
          + Agregar pausa
        </button>
      </div>

      {pauses.length === 0 ? (
        <div className="pause-empty">Sin pausas configuradas.</div>
      ) : (
        <div className="pause-card-list">
          {pauses.map((pause, index) => {
            const hasOtherLunch = pauses.some(
              (other, current) => current !== index && other.kind === "eatingBreak",
            );
            return (
              <article
                className={
                  pause.kind === "eatingBreak" ? "pause-card lunch" : "pause-card break"
                }
                key={index}
              >
                <div className="pause-card-header">
                  <span className="pause-card-title">
                    <span className="pause-card-dot" aria-hidden="true" />
                    Pausa {index + 1}
                  </span>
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

                <div className="pause-card-fields">
                  <label className="pause-field">
                    <span>Tipo</span>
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
                      <option value="break">Descanso</option>
                      <option
                        value="eatingBreak"
                        disabled={hasOtherLunch && pause.kind !== "eatingBreak"}
                      >
                        Almuerzo
                      </option>
                    </select>
                  </label>

                  <label className="pause-field">
                    <span>Duración</span>
                    <div className="input-with-unit">
                      <input
                        type="number"
                        min={1}
                        value={pause.minutes}
                        onChange={(event) =>
                          update(index, { minutes: Number(event.target.value) })
                        }
                      />
                      <span>min</span>
                    </div>
                  </label>
                </div>

                {pause.kind === "eatingBreak" ? (
                  <div className="pause-window">
                    <span className="pause-window-label">
                      Ventana de inicio del almuerzo
                    </span>
                    <div className="pause-card-fields">
                      <label className="pause-field">
                        <span>Desde</span>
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
                      </label>
                      <label className="pause-field">
                        <span>Hasta</span>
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
                      </label>
                    </div>
                  </div>
                ) : (
                  <p className="pause-card-caption">Descanso ligero entre bloques.</p>
                )}
              </article>
            );
          })}
        </div>
      )}
    </div>
  );
}
