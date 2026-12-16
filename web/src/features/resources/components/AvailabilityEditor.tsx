import { Plus, X } from "lucide-react";
import { WEEKDAYS } from "../../../workspace/format";
import type { AvailabilityWindowDto, Weekday } from "../../../workspace/types";
import { Button } from "../../../ui/Button";
import { compactSelectClass, compactTimeClass } from "../../../ui/Field";

interface AvailabilityEditorProps {
  windows: AvailabilityWindowDto[] | null | undefined;
  onChange: (windows: AvailabilityWindowDto[] | null) => void;
}

const AVAILABILITY_ROW =
  "grid grid-cols-[minmax(0,1fr)_minmax(0,0.85fr)_minmax(0,0.85fr)_28px] items-center gap-1.5";

export function AvailabilityEditor({ windows, onChange }: AvailabilityEditorProps) {
  if (!windows) {
    return (
      <div className="grid gap-2">
        <span className="text-xs text-ink-faint">Sin restricción declarada</span>
        <div>
          <Button
            variant="soft"
            size="sm"
            onClick={() => onChange([{ weekday: "Monday", start: "08:00", end: "16:40" }])}
          >
            <Plus className="size-3.5" aria-hidden="true" />
            Restringir disponibilidad
          </Button>
        </div>
      </div>
    );
  }

  const update = (index: number, patch: Partial<AvailabilityWindowDto>) => {
    onChange(
      windows.map((window, current) => (current === index ? { ...window, ...patch } : window)),
    );
  };

  return (
    <div className="grid gap-3">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <span className="text-[11px] font-semibold uppercase tracking-[0.12em] text-ink-faint">
          Disponibilidad
        </span>
        <div className="flex flex-wrap gap-1.5">
          <Button
            variant="action"
            size="xs"
            onClick={() =>
              onChange([...windows, { weekday: "Monday", start: "08:00", end: "16:40" }])
            }
          >
            <Plus className="size-3.5" aria-hidden="true" />
            Ventana
          </Button>
          <Button variant="ghost" size="xs" onClick={() => onChange(null)}>
            Sin restricción
          </Button>
        </div>
      </div>

      {windows.length === 0 ? (
        <p className="text-xs text-ink-faint">
          Sin ventanas: el recurso no estaría disponible.
        </p>
      ) : (
        <div className="grid gap-1.5">
          {windows.map((window, index) => (
            <div className={AVAILABILITY_ROW} key={index}>
              <select
                className={compactSelectClass}
                aria-label="Día de disponibilidad"
                value={window.weekday}
                onChange={(event) => update(index, { weekday: event.target.value as Weekday })}
              >
                {WEEKDAYS.map((day) => (
                  <option key={day.value} value={day.value}>
                    {day.label}
                  </option>
                ))}
              </select>
              <input
                type="time"
                className={compactTimeClass}
                aria-label="Inicio de disponibilidad"
                value={window.start}
                onChange={(event) => update(index, { start: event.target.value })}
              />
              <input
                type="time"
                className={compactTimeClass}
                aria-label="Fin de disponibilidad"
                value={window.end}
                onChange={(event) => update(index, { end: event.target.value })}
              />
              <Button
                variant="ghostDanger"
                size="iconSm"
                aria-label="Eliminar ventana"
                onClick={() => onChange(windows.filter((_, current) => current !== index))}
              >
                <X className="size-3.5" aria-hidden="true" />
              </Button>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
