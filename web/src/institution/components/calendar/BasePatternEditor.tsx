import { Plus, X } from "lucide-react";
import type { DayPatternDto, PauseDto } from "../../types";
import { Button } from "../../../ui/Button";
import { cx } from "../../../ui/cx";
import {
  Field,
  compactNumberClass,
  compactSelectClass,
  compactTimeClass,
  inputClass,
  selectClass,
} from "../../../ui/Field";

interface BasePatternEditorProps {
  pattern: DayPatternDto;
  onChange: (pattern: DayPatternDto) => void;
}

const PAUSE_GRID =
  "grid items-center gap-1.5 sm:grid-cols-[minmax(0,1fr)_52px_minmax(0,1.45fr)_28px]";

export function BasePatternEditor({ pattern, onChange }: BasePatternEditorProps) {
  return (
    <div className="grid gap-4">
      <div className="grid grid-cols-2 gap-3">
        <Field label="Inicio">
          <input
            type="time"
            className={inputClass}
            value={pattern.start}
            onChange={(event) => onChange({ ...pattern, start: event.target.value })}
          />
        </Field>
        <Field label="Fin">
          <input
            type="time"
            className={inputClass}
            value={pattern.end}
            onChange={(event) => onChange({ ...pattern, end: event.target.value })}
          />
        </Field>
      </div>

      <div className="grid grid-cols-2 gap-3 sm:grid-cols-[minmax(0,0.8fr)_minmax(0,0.8fr)_minmax(0,1.2fr)]">
        <Field label="Período">
          <div className="flex h-9 w-full min-w-0 items-center rounded-lg border border-line bg-surface transition-colors hover:border-line-strong focus-within:border-brand-600 focus-within:ring-2 focus-within:ring-brand-600/15">
            <input
              type="number"
              min={1}
              className="h-full min-w-0 flex-1 bg-transparent px-3 text-sm text-ink tabular-nums focus:outline-none"
              value={pattern.periodMinutes}
              onChange={(event) =>
                onChange({ ...pattern, periodMinutes: Number(event.target.value) })
              }
            />
            <span className="pr-3 text-xs font-medium text-ink-faint">min</span>
          </div>
        </Field>
        <Field label="Períodos/grupo">
          <input
            type="number"
            min={1}
            title="Períodos por grupo"
            className={inputClass}
            value={pattern.groupSize}
            onChange={(event) =>
              onChange({ ...pattern, groupSize: Number(event.target.value) })
            }
          />
        </Field>
        <Field label="Almuerzo" className="col-span-2 sm:col-span-1">
          <select
            className={selectClass}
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
        </Field>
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
    <div className="grid gap-2.5 border-t border-line pt-4">
      <div className="flex items-center justify-between gap-2">
        <span className="text-[11px] font-semibold uppercase tracking-[0.12em] text-ink-faint">
          Pausas
        </span>
        <Button
          variant="action"
          size="xs"
          onClick={() => onChange([...pauses, { kind: "break", minutes: 20 }])}
        >
          <Plus className="size-3.5" aria-hidden="true" />
          Pausa
        </Button>
      </div>

      {pauses.length === 0 ? (
        <p className="text-xs text-ink-faint">Sin pausas configuradas.</p>
      ) : (
        <div className="grid gap-1.5">
          <div
            className={`${PAUSE_GRID} hidden px-1 text-[10px] font-semibold uppercase tracking-[0.07em] text-ink-faint sm:grid`}
          >
            <span>Tipo</span>
            <span>Min</span>
            <span>Ventana de inicio</span>
            <span aria-hidden="true" />
          </div>
          {pauses.map((pause, index) => {
            const hasOtherLunch = pauses.some(
              (other, current) => current !== index && other.kind === "eatingBreak",
            );
            const isLunch = pause.kind === "eatingBreak";
            return (
              <div
                className={cx(
                  PAUSE_GRID,
                  "grid-cols-[minmax(0,1fr)_48px_28px] rounded-lg border px-1 py-1",
                  isLunch
                    ? "border-warning-line bg-warning-bg/60"
                    : "border-transparent",
                )}
                key={index}
              >
                <select
                  className={cx(compactSelectClass, "col-start-1 row-start-1")}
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
                  className={cx(compactNumberClass, "col-start-2 row-start-1")}
                  value={pause.minutes}
                  onChange={(event) =>
                    update(index, { minutes: Number(event.target.value) })
                  }
                />
                {isLunch ? (
                  <div className="col-span-3 col-start-1 row-start-2 grid grid-cols-[minmax(0,1fr)_auto_minmax(0,1fr)] items-center gap-1 sm:col-span-1 sm:col-start-3 sm:row-start-1">
                    <input
                      aria-label="Inicio de la ventana de almuerzo"
                      type="time"
                      className={compactTimeClass}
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
                    <span className="text-[10px] text-ink-faint" aria-hidden="true">
                      –
                    </span>
                    <input
                      aria-label="Fin de la ventana de almuerzo"
                      type="time"
                      className={compactTimeClass}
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
                  <span
                    className="hidden text-xs text-ink-faint sm:col-start-3 sm:row-start-1 sm:block"
                    aria-hidden="true"
                  >
                    —
                  </span>
                )}
                <Button
                  variant="ghostDanger"
                  size="iconSm"
                  className="col-start-3 row-start-1 sm:col-start-4 sm:row-start-1"
                  aria-label="Eliminar pausa"
                  onClick={() => onChange(pauses.filter((_, current) => current !== index))}
                >
                  <X className="size-3.5" aria-hidden="true" />
                </Button>
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
}
