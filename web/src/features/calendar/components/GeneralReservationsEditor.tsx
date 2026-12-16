import { Plus, X } from "lucide-react";
import { WEEKDAYS } from "../../../workspace/format";
import type { ReservedWindowDto, Weekday } from "../../../workspace/types";
import { cx } from "../../../ui/cx";
import { Button } from "../../../ui/Button";
import {
  compactInputClass,
  compactSelectClass,
  compactTimeClass,
} from "../../../ui/Field";
import { SectionHeading } from "../../../ui/SectionHeading";

interface GeneralReservationsEditorProps {
  reserved: ReservedWindowDto[];
  onChange: (reserved: ReservedWindowDto[]) => void;
}

const ROW_GRID =
  "grid grid-cols-[minmax(0,1fr)_80px_80px_28px] items-center gap-1.5 sm:grid-cols-[96px_76px_76px_minmax(0,1fr)_28px]";

export function GeneralReservationsEditor({
  reserved,
  onChange,
}: GeneralReservationsEditorProps) {
  const update = (index: number, patch: Partial<ReservedWindowDto>) => {
    onChange(
      reserved.map((window, current) =>
        current === index ? { ...window, ...patch } : window,
      ),
    );
  };

  const add = () => {
    onChange([
      ...reserved,
      {
        weekday: "Wednesday",
        start: "15:00",
        end: "16:40",
        purpose: "actividades institucionales",
      },
    ]);
  };

  return (
    <section className="grid gap-3 p-5">
      <SectionHeading
        title="Reservas generales"
        action={
          <Button variant="action" size="xs" onClick={add}>
            <Plus className="size-3.5" aria-hidden="true" />
            Reserva
          </Button>
        }
      />

      {reserved.length === 0 ? (
        <p className="text-xs text-ink-faint">Sin reservas configuradas.</p>
      ) : (
        <div className="grid gap-1.5">
          <div
            className={`${ROW_GRID} hidden px-1 text-[10px] font-semibold uppercase tracking-[0.07em] text-ink-faint sm:grid`}
          >
            <span>Día</span>
            <span>Desde</span>
            <span>Hasta</span>
            <span>Motivo</span>
            <span aria-hidden="true" />
          </div>
          {reserved.map((window, index) => (
            <div
              className={cx(
                ROW_GRID,
                "rounded-lg border border-line bg-surface p-2 sm:rounded-none sm:border-0 sm:bg-transparent sm:p-0",
              )}
              key={index}
            >
              <select
                className={cx(compactSelectClass, "col-start-1 row-start-1")}
                aria-label="Día de la reserva"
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
                className={cx(compactTimeClass, "col-start-2 row-start-1")}
                aria-label="Inicio de reserva"
                value={window.start}
                onChange={(event) => update(index, { start: event.target.value })}
              />
              <input
                type="time"
                className={cx(compactTimeClass, "col-start-3 row-start-1")}
                aria-label="Fin de reserva"
                value={window.end}
                onChange={(event) => update(index, { end: event.target.value })}
              />
              <input
                className={cx(
                  compactInputClass,
                  "col-span-4 col-start-1 row-start-2 sm:col-span-1 sm:col-start-4 sm:row-start-1",
                )}
                aria-label="Motivo de la reserva"
                placeholder="Motivo"
                value={window.purpose}
                onChange={(event) => update(index, { purpose: event.target.value })}
              />
              <Button
                variant="ghostDanger"
                size="iconSm"
                className="col-start-4 row-start-1 sm:col-start-5 sm:row-start-1"
                aria-label="Eliminar reserva"
                onClick={() => onChange(reserved.filter((_, current) => current !== index))}
              >
                <X className="size-3.5" aria-hidden="true" />
              </Button>
            </div>
          ))}
        </div>
      )}
    </section>
  );
}
