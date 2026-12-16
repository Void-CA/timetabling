import { percent, sectionLabel, subjectName } from "../../lib";
import type { EvaluationDto, InstitutionDto } from "../../types";

export function CoverageTable({
  institution,
  evaluation,
}: {
  institution: InstitutionDto;
  evaluation: EvaluationDto;
}) {
  return (
    <div className="table-wrap">
      <table className="data-table">
        <thead>
          <tr>
            <th>Sección</th>
            <th>Materia</th>
            <th>Sesiones</th>
            <th>Períodos</th>
            <th>Sin ubicar</th>
            <th>Cobertura</th>
          </tr>
        </thead>
        <tbody>
          {evaluation.coverage.map((section) => (
            <tr key={section.sectionId}>
              <td>{sectionLabel(institution, section.sectionId)}</td>
              <td>{subjectName(institution, section.subjectId)}</td>
              <td>
                {section.scheduledSessions}/{section.requiredSessions}
              </td>
              <td>
                {section.scheduledPeriods}/{section.requiredPeriods}
              </td>
              <td>{section.unplacedSessions}</td>
              <td>{percent(section.completionRatio)}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
