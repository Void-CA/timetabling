import { Trash2 } from "lucide-react";
import { nextId } from "../../../workspace/format";
import { MasterDetail } from "../../../shared/MasterDetail";
import type { CohortDto } from "../../../workspace/types";
import { useWorkspace } from "../../../workspace/WorkspaceContext";
import { Button } from "../../../ui/Button";
import { Field, inputClass } from "../../../ui/Field";

export function CohortsPage() {
  const { workspace, updateInstitution } = useWorkspace();
  if (!workspace) return null;
  const { institution } = workspace.parameters;

  const groupCount = (cohortId: string) =>
    institution.studentGroups.filter((group) => group.cohortId === cohortId).length;

  return (
    <MasterDetail<CohortDto>
      items={institution.cohorts}
      onChange={(cohorts) => updateInstitution({ ...institution, cohorts })}
      getId={(cohort) => cohort.id}
      getTitle={(cohort) => cohort.name || "Cohorte sin nombre"}
      getMeta={(cohort) => `${groupCount(cohort.id)} grupos`}
      createItem={() => ({
        id: nextId(institution.cohorts, "cohorte"),
        name: "Nueva cohorte",
      })}
      addLabel="Cohorte"
      renderDetail={(cohort, _index, update, remove) => (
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
          <Field label="Nombre">
            <input
              className={inputClass}
              value={cohort.name}
              onChange={(event) => update({ name: event.target.value })}
            />
          </Field>
          <p className="text-xs leading-relaxed text-ink-faint">
            Etiqueta organizativa (carrera / año). Tiene {groupCount(cohort.id)} grupos.
          </p>
        </div>
      )}
    />
  );
}
