import { weekdayLabel } from "../../lib";
import type { ReservedWindowDto, Weekday } from "../../types";

interface ReservationsEditorProps {
  weekday: Weekday;
  reserved: ReservedWindowDto[];
  onChange: (reserved: ReservedWindowDto[]) => void;
}

export function ReservationsEditor({
  weekday,
  reserved,
  onChange,
}: ReservationsEditorProps) {
  const rows = reserved
    .map((window, index) => ({ window, index }))
    .filter(({ window }) => window.weekday === weekday);

  const update = (index: number, patch: Partial<ReservedWindowDto>) => {
    onChange(
      reserved.map((window, current) =>
        current === index ? { ...window, ...patch } : window,
      ),
    );
  };

  const remove = (index: number) => {
    onChange(reserved.filter((_, current) => current !== index));
  };

  const add = () => {
    onChange([
      ...reserved,
      {
        weekday,
        start: "15:00",
        end: "16:40",
        purpose: "actividades institucionales",
      },
    ]);
  };

  return (
    <div className="reservations-editor">
      <div className="config-heading">
        <h3>Reservas del {weekdayLabel(weekday).toLowerCase()}</h3>
        <button type="button" className="add-button" onClick={add}>
          + Reserva
        </button>
      </div>

      {rows.length === 0 ? (
        <p className="muted">Sin bloques reservados para este día.</p>
      ) : (
        <div className="reservation-list">
          {rows.map(({ window, index }) => (
            <div className="reservation-row" key={index}>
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
                value={window.purpose}
                onChange={(event) => update(index, { purpose: event.target.value })}
              />
              <button
                type="button"
                className="icon-button"
                aria-label="Eliminar reserva"
                onClick={() => remove(index)}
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
