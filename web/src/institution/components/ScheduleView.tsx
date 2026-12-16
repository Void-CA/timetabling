import {
  groupLabel,
  sectionLabel,
  spaceName,
  subjectName,
  teacherName,
  weekdayLabel,
} from "../lib";
import type { InstitutionDto, ScheduleEntryDto } from "../types";

interface ScheduleViewProps {
  institution: InstitutionDto;
  schedule: ScheduleEntryDto[];
}

export function ScheduleView({ institution, schedule }: ScheduleViewProps) {
  if (schedule.length === 0) {
    return <p className="muted">Sin sesiones asignadas.</p>;
  }

  return (
    <div className="table-wrap">
      <table className="data-table">
        <thead>
          <tr>
            <th>Día</th>
            <th>Horario</th>
            <th>Materia</th>
            <th>Sección</th>
            <th>Grupos</th>
            <th>Docente</th>
            <th>Espacio</th>
          </tr>
        </thead>
        <tbody>
          {schedule.map((entry, index) => (
            <tr
              key={`${entry.sectionId}-${entry.sessionIndex}-${index}`}
              className={entry.end ? undefined : "invalid-row"}
            >
              <td>{weekdayLabel(entry.weekday)}</td>
              <td className="nowrap">
                {entry.start}
                {entry.end ? `–${entry.end}` : " → ?"}
              </td>
              <td>{subjectName(institution, entry.subjectId)}</td>
              <td>{sectionLabel(institution, entry.sectionId)}</td>
              <td>{entry.groupIds.map((id) => groupLabel(institution, id)).join(", ") || "—"}</td>
              <td>{teacherName(institution, entry.teacherId)}</td>
              <td>{spaceName(institution, entry.spaceId)}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
