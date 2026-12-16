import { Trash2 } from "lucide-react";
import { groupLabel, nextId } from "../../../workspace/format";
import { MasterDetail } from "../../../shared/MasterDetail";
import type { StudentGroupDto } from "../../../workspace/types";
import { useWorkspace } from "../../../workspace/WorkspaceContext";
import { Button } from "../../../ui/Button";
import { Field, fieldGridClass, inputClass, selectClass } from "../../../ui/Field";

export function GroupsPage() {
  const { workspace, updateInstitution } = useWorkspace();
  if (!workspace) return null;
  const { institution } = workspace.parameters;

  return (
    <MasterDetail<StudentGroupDto>
      items={institution.studentGroups}
      onChange={(studentGroups) => updateInstitution({ ...institution, studentGroups })}
      getId={(group) => group.id}
      getTitle={(group) => groupLabel(institution, group.id)}
      getMeta={(group) => `${group.size} estudiantes`}
      createItem={() => ({
        id: nextId(institution.studentGroups, "grupo"),
        cohortId: institution.cohorts[0]?.id ?? "",
        size: 30,
      })}
      addLabel="Grupo"
      renderDetail={(group, _index, update, remove) => (
        <div className="grid gap-4">
          <div className="flex flex-wrap items-start justify-between gap-3">
            <h3 className="text-base font-semibold tracking-tight text-ink">
              {groupLabel(institution, group.id)}
            </h3>
            <Button variant="danger" size="sm" onClick={remove}>
              <Trash2 className="size-3.5" aria-hidden="true" />
              Eliminar grupo
            </Button>
          </div>
          <div className={fieldGridClass}>
            <Field label="Cohorte">
              <select
                className={selectClass}
                value={group.cohortId}
                onChange={(event) => update({ cohortId: event.target.value })}
              >
                {institution.cohorts.map((cohort) => (
                  <option key={cohort.id} value={cohort.id}>
                    {cohort.name}
                  </option>
                ))}
              </select>
            </Field>
            <Field label="Tamaño">
              <input
                className={inputClass}
                type="number"
                min={1}
                value={group.size}
                onChange={(event) => update({ size: Number(event.target.value) })}
              />
            </Field>
          </div>
          <p className="text-xs leading-relaxed text-ink-faint">
            Unidad atómica de estudiantes para matrícula y solapes.
          </p>
        </div>
      )}
    />
  );
}
