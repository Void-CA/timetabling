import { Trash2 } from "lucide-react";
import { areaName, nextId } from "../../../workspace/format";
import { SPACE_KINDS } from "../../../workspace/spaceKinds";
import { MasterDetail } from "../../../shared/MasterDetail";
import type { SubjectDto } from "../../../workspace/types";
import { useWorkspace } from "../../../workspace/WorkspaceContext";
import { ConfirmButton } from "../../../ui/ConfirmButton";
import { NumberInput } from "../../../ui/NumberInput";
import { Field, fieldGridClass, inputClass, selectClass } from "../../../ui/Field";

export function SubjectsPage() {
  const { workspace, updateInstitution } = useWorkspace();
  if (!workspace) return null;
  const { institution } = workspace.parameters;

  return (
    <MasterDetail<SubjectDto>
      items={institution.subjects}
      onChange={(subjects) => updateInstitution({ ...institution, subjects })}
      getId={(subject) => subject.id}
      getTitle={(subject) => subject.name || "Materia sin nombre"}
      getMeta={(subject) =>
        `${areaName(institution, subject.areaId)} · ${subject.weeklyPeriods} períodos`
      }
      createItem={() => ({
        id: nextId(institution.subjects, "materia"),
        name: "Nueva materia",
        areaId: institution.areas[0]?.id ?? "",
        weeklyPeriods: 4,
        requiredKind: "aula",
      })}
      addLabel="Materia"
      renderDetail={(subject, _index, update, remove) => (
        <div className="grid gap-4">
          <div className="flex flex-wrap items-start justify-between gap-3">
            <h3 className="text-base font-semibold tracking-tight text-ink">
              {subject.name || "Materia sin nombre"}
            </h3>
            <ConfirmButton
              variant="danger"
              size="sm"
              onConfirm={remove}
              confirmTitle="Eliminar materia"
              confirmMessage={`Se eliminará la materia "${subject.name}". Los grupos y demandas que la referencian quedarán inconsistentes hasta que se corrija.`}
              confirmLabel="Eliminar materia"
            >
              <Trash2 className="size-3.5" aria-hidden="true" />
              Eliminar materia
            </ConfirmButton>
          </div>
          <div className={fieldGridClass}>
            <Field label="Nombre">
              <input
                className={inputClass}
                value={subject.name}
                onChange={(event) => update({ name: event.target.value })}
              />
            </Field>
            <Field label="Área principal">
              <select
                className={selectClass}
                value={subject.areaId}
                onChange={(event) => update({ areaId: event.target.value })}
              >
                {institution.areas.map((area) => (
                  <option key={area.id} value={area.id}>
                    {area.name}
                  </option>
                ))}
              </select>
            </Field>
            <Field label="Períodos semanales">
              <NumberInput
                className={inputClass}
                min={1}
                value={subject.weeklyPeriods}
                onValueChange={(weeklyPeriods) => update({ weeklyPeriods })}
              />
            </Field>
            <Field label="Tipo de espacio requerido">
              <select
                className={selectClass}
                value={subject.requiredKind}
                onChange={(event) =>
                  update({ requiredKind: event.target.value as SubjectDto["requiredKind"] })
                }
              >
                {SPACE_KINDS.map((kind) => (
                  <option key={kind.value} value={kind.value}>
                    {kind.label}
                  </option>
                ))}
              </select>
            </Field>
          </div>
          <p className="text-xs leading-relaxed text-ink-faint">
            La habilitación docente se valida por esta área principal. La carga y el tipo de
            espacio son los valores por defecto al generar grupos desde la demanda.
          </p>
        </div>
      )}
    />
  );
}
