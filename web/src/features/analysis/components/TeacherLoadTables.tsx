import { groupLabel, subjectName, teacherName } from "../../../workspace/format";
import type { EvaluationDto, InstitutionDto } from "../../../workspace/types";
import { Badge, type BadgeTone } from "../../../ui/Badge";
import { DataTable } from "../../../ui/DataTable";

const STATUS_LABELS: Record<string, string> = {
  withinRecommended: "Dentro de lo recomendado",
  aboveRecommended: "Sobre lo recomendado",
  alert: "Alerta",
};

const STATUS_TONES: Record<string, BadgeTone> = {
  withinRecommended: "success",
  aboveRecommended: "warning",
  alert: "danger",
};

export function TeacherLoadTables({
  institution,
  evaluation,
}: {
  institution: InstitutionDto;
  evaluation: EvaluationDto;
}) {
  return (
    <div className="grid gap-5">
      <section className="grid content-start gap-3">
        <h4 className="text-sm font-semibold text-ink">Carga semanal por docente</h4>
        <DataTable
          headers={["Docente", "Períodos", "Estado"]}
          rows={evaluation.teacherLoads.map((load) => ({
            key: load.teacherId,
            cells: [
              teacherName(institution, load.teacherId),
              load.periods,
              <Badge tone={STATUS_TONES[load.status] ?? "neutral"}>
                {STATUS_LABELS[load.status] ?? load.status}
              </Badge>,
            ],
          }))}
        />
      </section>

      <section className="grid content-start gap-3">
        <h4 className="text-sm font-semibold text-ink">
          Preferencias blandas: docente con varias materias en un grupo
        </h4>
        {evaluation.teacherGroupPreferences.length === 0 ? (
          <p className="text-sm text-ink-faint">Sin coincidencias.</p>
        ) : (
          <DataTable
            headers={["Docente", "Grupo", "Materias"]}
            rows={evaluation.teacherGroupPreferences.map((preference, index) => ({
              key: index,
              cells: [
                teacherName(institution, preference.teacherId),
                groupLabel(institution, preference.studentGroupId),
                preference.subjectIds
                  .map((id) => subjectName(institution, id))
                  .join(", "),
              ],
            }))}
          />
        )}
      </section>
    </div>
  );
}
