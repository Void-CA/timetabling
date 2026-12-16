import { weekdayLabel } from "../../lib";
import type { SlotUsageDto } from "../../types";

export function SlotUsageTable({ slots }: { slots: SlotUsageDto[] }) {
  return (
    <div className="table-wrap">
      <table className="data-table compact">
        <thead>
          <tr>
            <th>Día</th>
            <th>Horario</th>
            <th>Sesiones</th>
          </tr>
        </thead>
        <tbody>
          {slots.map((slot, index) => (
            <tr key={index} className={slot.sessions === 0 ? "muted-row" : undefined}>
              <td>{weekdayLabel(slot.weekday)}</td>
              <td className="nowrap">
                {slot.start}–{slot.end}
              </td>
              <td>{slot.sessions}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
