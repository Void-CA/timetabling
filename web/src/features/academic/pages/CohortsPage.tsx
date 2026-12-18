import { Trash2 } from "lucide-react";
import { nextId, studyPlanName } from "../../../workspace/format";
import { MasterDetail } from "../../../shared/MasterDetail";
import type { CohortDto } from "../../../workspace/types";
import { useWorkspace } from "../../../workspace/WorkspaceContext";
import { Button } from "../../../ui/Button";
import { Field, fieldGridClass, inputClass, selectClass } from "../../../ui/Field";

export function CohortsPage() {
  const { workspace, updateInstitution } = useWorkspace();
  if (!workspace) return null;
  const { institution } = workspace.parameters;

  const groupCount = (cohortId: string) =>
    institution.studentGroups.filter((group) => group.cohortId === cohortId).length;

  const meta = (cohort: CohortDto) => {
    const groups = `${groupCount(cohort.id)} grupos`;
    const students = cohort.students ? `${cohort.students} estudiantes` : "sin matrícula";
    const plan = cohort.studyPlanId
      ? ` · ${studyPlanName(institution, cohort.studyPlanId)}${cohort.level ? ` · nivel ${cohort.level}` : ""}`
      : "";
    return `${groups} · ${students}${plan}`;
  };

  return (
    <MasterDetail<CohortDto>
      items={institution.cohorts}
      onChange={(cohorts) => updateInstitution({ ...institution, cohorts })}
      getId={(cohort) => cohort.id}
      getTitle={(cohort) => cohort.name || "Cohorte sin nombre"}
      getMeta={meta}
      createItem={() => ({
        id: nextId(institution.cohorts, "cohorte"),
        name: "Nueva cohorte",
        studyPlanId: null,
        level: null,
        students: null,
      })}
      addLabel="Cohorte"
      renderDetail={(cohort, _index, update, remove) => {
        const selectedPlan = cohort.studyPlanId
          ? institution.studyPlans.find((plan) => plan.id === cohort.studyPlanId)
          : undefined;

        return (
          <div className="grid gap-4">
            <div className="flex flex-wrap items-start justify-between gap-3">
              <h3 className="text-base font-semibold tracking-tight text-ink">
                {cohort.name || "Cohorte sin nombre"}
              </h3>
              <Button variant="danger" size="sm" onClick={remove}>
                <Trash2 className="size-3.5" aria-hidden="true" />
                Eliminar cohorte
              </Button>
            </div>
            <div className={fieldGridClass}>
              <Field label="Nombre">
                <input
                  className={inputClass}
                  value={cohort.name}
                  onChange={(event) => update({ name: event.target.value })}
                />
              </Field>
              <Field label="Estudiantes (opcional para grupos automáticos)">
                <input
                  className={inputClass}
                  type="number"
                  min={1}
                  placeholder="sin matrícula"
                  value={cohort.students ?? ""}
                  onChange={(event) =>
                    update({
                      students:
                        event.target.value === "" ? null : Number(event.target.value),
                    })
                  }
                />
              </Field>
              <Field label="Plan de estudios (opcional)">
                <select
                  className={selectClass}
                  value={cohort.studyPlanId ?? ""}
                  onChange={(event) => {
                    const value = event.target.value;
                    const plan = institution.studyPlans.find((item) => item.id === value);
                    update({
                      studyPlanId: value === "" ? null : value,
                      level: value === "" ? null : Math.min(cohort.level ?? 1, Math.max(plan?.levels.length ?? 1, 1)),
                    });
                  }}
                >
                  <option value="">Sin plan</option>
                  {institution.studyPlans.map((plan) => (
                    <option key={plan.id} value={plan.id}>
                      {plan.name}
                    </option>
                  ))}
                </select>
              </Field>
              <Field label="Nivel actual">
                <select
                  className={selectClass}
                  value={selectedPlan ? (cohort.level ?? 1) : ""}
                  disabled={!selectedPlan}
                  onChange={(event) => update({ level: Number(event.target.value) })}
                >
                  {selectedPlan ? (
                    selectedPlan.levels.map((label, index) => (
                      <option key={index} value={index + 1}>
                        {index + 1} · {label}
                      </option>
                    ))
                  ) : (
                    <option value="">Elegí un plan primero</option>
                  )}
                </select>
              </Field>
            </div>
            <p className="text-xs leading-relaxed text-ink-faint">
              Etiqueta organizativa con vínculo opcional a un plan y nivel. Tiene{" "}
              {groupCount(cohort.id)} grupos. Si declarás estudiantes, podés generar los grupos
              automáticamente desde la pestaña Grupos.
            </p>
          </div>
        );
      }}
    />
  );
}
