import { groupLabel, subjectName, teacherName } from "../../lib";
import type { EvaluationDto, InstitutionDto } from "../../types";

const STATUS_LABELS: Record<string, string> = {
  withinRecommended: "Dentro de lo recomendado",
  aboveRecommended: "Sobre lo recomendado",
  alert: "Alerta",
};

export function TeacherLoadTables({
  institution,
  evaluation,
}: {
  institution: InstitutionDto;
  evaluation: EvaluationDto;
}) {
  return (
    <div className="view-stack">
      <section className="report-block">
        <h4>Carga semanal por docente</h4>
        <div className="table-wrap">
          <table className="data-table">
            <thead>
              <tr>
                <th>Docente</th>
                <th>Períodos</th>
                <th>Estado</th>
              </tr>
            </thead>
            <tbody>
              {evaluation.teacherLoads.map((load) => (
                <tr key={load.teacherId}>
                  <td>{teacherName(institution, load.teacherId)}</td>
                  <td>{load.periods}</td>
                  <td>{STATUS_LABELS[load.status] ?? load.status}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </section>

      <section className="report-block">
        <h4>Preferencias blandas: docente con varias materias en un grupo</h4>
        {evaluation.teacherGroupPreferences.length === 0 ? (
          <p className="muted">Sin coincidencias.</p>
        ) : (
          <div className="table-wrap">
            <table className="data-table">
              <thead>
                <tr>
                  <th>Docente</th>
                  <th>Grupo</th>
                  <th>Materias</th>
                </tr>
              </thead>
              <tbody>
                {evaluation.teacherGroupPreferences.map((preference, index) => (
                  <tr key={index}>
                    <td>{teacherName(institution, preference.teacherId)}</td>
                    <td>{groupLabel(institution, preference.studentGroupId)}</td>
                    <td>
                      {preference.subjectIds
                        .map((id) => subjectName(institution, id))
                        .join(", ")}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </section>
    </div>
  );
}
