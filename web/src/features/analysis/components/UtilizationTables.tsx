import { percent, spaceName, teacherName } from "../../../workspace/format";
import type { EvaluationDto, InstitutionDto } from "../../../workspace/types";
import { DataTable } from "../../../ui/DataTable";

export function UtilizationTables({
  institution,
  evaluation,
}: {
  institution: InstitutionDto;
  evaluation: EvaluationDto;
}) {
  return (
    <div className="grid gap-5 lg:grid-cols-2">
      <section className="grid content-start gap-3">
        <h4 className="text-sm font-semibold text-ink">Espacios</h4>
        <DataTable
          headers={["Espacio", "Usados", "Disponibles", "Uso"]}
          rows={evaluation.spaceUtilization.map((space) => ({
            key: space.spaceId,
            cells: [
              spaceName(institution, space.spaceId),
              space.usedPeriods,
              space.availablePeriods,
              percent(space.ratio),
            ],
          }))}
        />
      </section>

      <section className="grid content-start gap-3">
        <h4 className="text-sm font-semibold text-ink">Docentes</h4>
        <DataTable
          headers={["Docente", "Usados", "Disponibles", "Uso"]}
          rows={evaluation.teacherUtilization.map((teacher) => ({
            key: teacher.teacherId,
            cells: [
              teacherName(institution, teacher.teacherId),
              teacher.usedPeriods,
              teacher.availablePeriods,
              percent(teacher.ratio),
            ],
          }))}
        />
      </section>
    </div>
  );
}
