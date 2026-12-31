import { timeToMinutes } from "../../../lib/time";
import { weekdayLabel } from "../../../workspace/format";
import type {
  ReservedWindowDto,
  TemporalBlockDto,
  TemporalBlockKind,
  TemporalDayViewDto,
} from "../../../workspace/types";
import { cx } from "../../../ui/cx";

const LABELS: Record<TemporalBlockKind, string> = {
  academic: "Académico",
  break: "Descanso",
  eatingBreak: "Almuerzo",
  unavailable: "No disponible",
};

const LEGEND: { kind: TemporalBlockKind; label: string }[] = [
  { kind: "academic", label: "Académico" },
  { kind: "break", label: "Descanso" },
  { kind: "eatingBreak", label: "Almuerzo" },
  { kind: "unavailable", label: "No disponible" },
];

const KIND_CELL: Record<TemporalBlockKind, string> = {
  academic: "border-kind-academic-line bg-kind-academic-bg text-kind-academic-text",
  break: "border-kind-break-line bg-kind-break-bg text-kind-break-text",
  eatingBreak: "border-kind-eating-line bg-kind-eating-bg text-kind-eating-text",
  unavailable:
    "border-kind-unavailable-line bg-kind-unavailable-bg text-kind-unavailable-text",
};

const KIND_SWATCH: Record<TemporalBlockKind, string> = {
  academic: "bg-kind-academic-text",
  break: "bg-kind-break-text",
  eatingBreak: "bg-kind-eating-text",
  unavailable: "bg-kind-unavailable-text",
};

const RESERVED_CELL = "border-warning-line bg-warning-bg text-warning";
const RESERVED_SWATCH = "bg-warning";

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
    <div className="grid gap-3">
      <div className="overflow-x-auto pb-1">
        <table className="w-full min-w-[600px] table-fixed border-separate border-spacing-1">
          <thead>
            <tr>
              <th
                scope="col"
                className="w-24 pb-1 text-left align-bottom text-[10px] font-semibold uppercase tracking-[0.12em] text-ink-faint"
              >
                Horario
              </th>
              {days.map((day) => (
                <th
                  key={day.weekday}
                  scope="col"
                  className="pb-1 text-center text-xs font-semibold text-ink-muted"
                >
                  {weekdayLabel(day.weekday)}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {blocks.map((block, index) => (
              <tr key={`${block.start}-${block.end}-${index}`}>
                <th
                  scope="row"
                  className="whitespace-nowrap pr-1 text-left align-middle text-[11px] font-medium tabular-nums text-ink-faint"
                >
                  {block.start}–{block.end}
                </th>
                {days.map((day) => {
                  const reservation = findReservation(block, day);
                  return (
                    <td key={day.weekday} className="p-0">
                      <div
                        className={cx(
                          "flex min-h-9 items-center justify-center rounded-lg border px-1.5 py-1 text-center text-[11px] font-semibold leading-tight",
                          reservation ? RESERVED_CELL : KIND_CELL[block.kind],
                        )}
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

      <div className="flex flex-wrap gap-x-4 gap-y-2 text-[11px] text-ink-muted">
        {LEGEND.map((item) => (
          <span className="inline-flex items-center gap-1.5" key={item.kind}>
            <span
              className={cx("size-2.5 rounded-sm", KIND_SWATCH[item.kind])}
              aria-hidden="true"
            />
            {item.label}
          </span>
        ))}
        <span className="inline-flex items-center gap-1.5">
          <span className={cx("size-2.5 rounded-sm", RESERVED_SWATCH)} aria-hidden="true" />
          Reservado
        </span>
      </div>
    </div>
  );
}
