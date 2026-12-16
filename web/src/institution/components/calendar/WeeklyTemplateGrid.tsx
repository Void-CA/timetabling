import { timeToMinutes } from "../../../lib/time";
import { weekdayLabel } from "../../lib";
import type {
  ReservedWindowDto,
  TemporalBlockDto,
  TemporalBlockKind,
  TemporalDayViewDto,
} from "../../types";

const LABELS: Record<TemporalBlockKind, string> = {
  academic: "Académico",
  break: "Break",
  eatingBreak: "Almuerzo",
  unavailable: "No disponible",
};

const LEGEND: { kind: TemporalBlockKind; label: string }[] = [
  { kind: "academic", label: "Académico" },
  { kind: "break", label: "Break" },
  { kind: "eatingBreak", label: "Almuerzo" },
  { kind: "unavailable", label: "No disponible" },
];

interface WeeklyTemplateGridProps {
  blocks: TemporalBlockDto[];
  days: TemporalDayViewDto[];
}

function findReservation(
  block: TemporalBlockDto,
  day: TemporalDayViewDto,
): ReservedWindowDto | undefined {
  const blockStart = timeToMinutes(block.start);
  const blockEnd = timeToMinutes(block.end);

  return day.reserved.find((window) => {
    const windowStart = timeToMinutes(window.start);
    const windowEnd = timeToMinutes(window.end);
    return windowStart < blockEnd && blockStart < windowEnd;
  });
}

export function WeeklyTemplateGrid({ blocks, days }: WeeklyTemplateGridProps) {
  return (
    <div className="weekly-grid-panel">
      <div className="weekly-grid-scroll">
        <table className="weekly-grid">
          <thead>
            <tr>
              <th scope="col">Horario</th>
              {days.map((day) => (
                <th key={day.weekday} scope="col">
                  {weekdayLabel(day.weekday)}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {blocks.map((block, index) => (
              <tr key={`${block.start}-${block.end}-${index}`}>
                <th scope="row" className="weekly-grid-time">
                  {block.start}–{block.end}
                </th>
                {days.map((day) => {
                  const reservation = findReservation(block, day);
                  return (
                    <td key={day.weekday}>
                      <div
                        className={[
                          "weekly-grid-cell",
                          `kind-${block.kind}`,
                          reservation ? "reserved" : "",
                        ]
                          .filter(Boolean)
                          .join(" ")}
                        title={
                          reservation
                            ? `Reservado: ${reservation.start}–${reservation.end} · ${reservation.purpose}`
                            : `${LABELS[block.kind]} · ${block.minutes} min`
                        }
                      >
                        {reservation ? "Reservado" : LABELS[block.kind]}
                      </div>
                    </td>
                  );
                })}
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      <div className="weekly-grid-legend">
        {LEGEND.map((item) => (
          <span className="legend-item" key={item.kind}>
            <span className={`legend-swatch kind-${item.kind}`} />
            {item.label}
          </span>
        ))}
        <span className="legend-item">
          <span className="legend-swatch reserved" />
          Reservado
        </span>
      </div>
    </div>
  );
}
