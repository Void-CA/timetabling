import { WEEKDAYS } from "../../lib";
import type { ReservedWindowDto, Weekday } from "../../types";

interface GeneralReservationsEditorProps {
  reserved: ReservedWindowDto[];
  onChange: (reserved: ReservedWindowDto[]) => void;
}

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
    <section className="config-section">
      <div className="config-section-head">
        <h3>Reservas generales</h3>
        <button type="button" className="config-action" onClick={add}>
          + Reserva
        </button>
      </div>

      {reserved.length === 0 ? (
        <p className="config-empty">Sin reservas configuradas.</p>
      ) : (
        <div className="config-table">
          <div className="config-table-head reservation-table-grid">
            <span>Día</span>
            <span>Desde</span>
            <span>Hasta</span>
            <span>Motivo</span>
            <span />
          </div>
          {reserved.map((window, index) => (
            <div className="config-table-row reservation-table-grid" key={index}>
              <select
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
                aria-label="Inicio de reserva"
                value={window.start}
                onChange={(event) => update(index, { start: event.target.value })}
              />
              <input
                type="time"
                aria-label="Fin de reserva"
                value={window.end}
                onChange={(event) => update(index, { end: event.target.value })}
              />
              <input
                aria-label="Motivo de la reserva"
                placeholder="Motivo"
                value={window.purpose}
                onChange={(event) => update(index, { purpose: event.target.value })}
              />
              <button
                type="button"
                className="config-remove"
                aria-label="Eliminar reserva"
                onClick={() =>
                  onChange(reserved.filter((_, current) => current !== index))
                }
              >
                ×
              </button>
            </div>
          ))}
        </div>
      )}
    </section>
  );
}
