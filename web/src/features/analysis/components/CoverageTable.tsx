import { percent, sectionLabel, subjectName } from "../../../workspace/format";
import type { EvaluationDto, InstitutionDto } from "../../../workspace/types";
import { DataTable } from "../../../ui/DataTable";

export function CoverageTable({
  institution,
  evaluation,
}: {
  institution: InstitutionDto;
  evaluation: EvaluationDto;
}) {
  return (
    <DataTable
      headers={["Sección", "Materia", "Sesiones", "Períodos", "Sin ubicar", "Cobertura"]}
      rows={evaluation.coverage.map((section) => ({
        key: section.sectionId,
        cells: [
          sectionLabel(institution, section.sectionId),
          subjectName(institution, section.subjectId),
          `${section.scheduledSessions}/${section.requiredSessions}`,
          `${section.scheduledPeriods}/${section.requiredPeriods}`,
          section.unplacedSessions,
          percent(section.completionRatio),
        ],
      }))}
    />
  );
}
