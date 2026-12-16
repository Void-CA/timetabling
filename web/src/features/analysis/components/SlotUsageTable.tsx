import { weekdayLabel } from "../../../workspace/format";
import type { SlotUsageDto } from "../../../workspace/types";
import { DataTable, tableMutedRowClass } from "../../../ui/DataTable";

export function SlotUsageTable({ slots }: { slots: SlotUsageDto[] }) {
  return (
    <DataTable
      compact
      headers={["Día", "Horario", "Sesiones"]}
      rows={slots.map((slot, index) => ({
        key: index,
        className: slot.sessions === 0 ? tableMutedRowClass : undefined,
        cells: [
          weekdayLabel(slot.weekday),
          <span className="whitespace-nowrap tabular-nums">
            {slot.start}–{slot.end}
          </span>,
          slot.sessions,
        ],
      }))}
    />
  );
}
