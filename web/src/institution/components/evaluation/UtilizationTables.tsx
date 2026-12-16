import { percent, spaceName, teacherName } from "../../lib";
import type { EvaluationDto, InstitutionDto } from "../../types";

export function UtilizationTables({
  institution,
  evaluation,
}: {
  institution: InstitutionDto;
  evaluation: EvaluationDto;
}) {
  return (
    <div className="view-stack">
      <div className="report-columns">
        <section className="report-block">
          <h4>Espacios</h4>
          <div className="table-wrap">
            <table className="data-table">
              <thead>
                <tr>
                  <th>Espacio</th>
                  <th>Usados</th>
                  <th>Disponibles</th>
                  <th>Uso</th>
                </tr>
              </thead>
              <tbody>
                {evaluation.spaceUtilization.map((space) => (
                  <tr key={space.spaceId}>
                    <td>{spaceName(institution, space.spaceId)}</td>
                    <td>{space.usedPeriods}</td>
                    <td>{space.availablePeriods}</td>
                    <td>{percent(space.ratio)}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </section>

        <section className="report-block">
          <h4>Docentes</h4>
          <div className="table-wrap">
            <table className="data-table">
              <thead>
                <tr>
                  <th>Docente</th>
                  <th>Usados</th>
                  <th>Disponibles</th>
                  <th>Uso</th>
                </tr>
              </thead>
              <tbody>
                {evaluation.teacherUtilization.map((teacher) => (
                  <tr key={teacher.teacherId}>
                    <td>{teacherName(institution, teacher.teacherId)}</td>
                    <td>{teacher.usedPeriods}</td>
                    <td>{teacher.availablePeriods}</td>
                    <td>{percent(teacher.ratio)}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </section>
      </div>
    </div>
  );
}
