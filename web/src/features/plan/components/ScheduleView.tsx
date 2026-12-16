import {
  groupLabel,
  sectionLabel,
  spaceName,
  subjectName,
  teacherName,
  weekdayLabel,
} from "../../../workspace/format";
import type { InstitutionDto, ScheduleEntryDto } from "../../../workspace/types";
import { DataTable, tableDangerRowClass } from "../../../ui/DataTable";

interface ScheduleViewProps {
  institution: InstitutionDto;
  schedule: ScheduleEntryDto[];
}

export function ScheduleView({ institution, schedule }: ScheduleViewProps) {
  if (schedule.length === 0) {
    return <p className="text-sm text-ink-faint">Sin sesiones asignadas.</p>;
  }

  return (
    <DataTable
      headers={["Día", "Horario", "Materia", "Sección", "Grupos", "Docente", "Espacio"]}
      rows={schedule.map((entry, index) => ({
        key: `${entry.sectionId}-${entry.sessionIndex}-${index}`,
        className: entry.end ? undefined : tableDangerRowClass,
        cells: [
          weekdayLabel(entry.weekday),
          <span className="whitespace-nowrap tabular-nums">
            {entry.start}
            {entry.end ? `–${entry.end}` : " → ?"}
          </span>,
          subjectName(institution, entry.subjectId),
          sectionLabel(institution, entry.sectionId),
          entry.groupIds.map((id) => groupLabel(institution, id)).join(", ") || "—",
          teacherName(institution, entry.teacherId),
          spaceName(institution, entry.spaceId),
        ],
      }))}
    />
  );
}
