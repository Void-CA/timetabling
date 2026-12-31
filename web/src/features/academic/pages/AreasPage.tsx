import { Trash2 } from "lucide-react";
import { nextId } from "../../../workspace/format";
import { MasterDetail } from "../../../shared/MasterDetail";
import type { AreaDto } from "../../../workspace/types";
import { useWorkspace } from "../../../workspace/WorkspaceContext";
import { ConfirmButton } from "../../../ui/ConfirmButton";
import { Field, inputClass } from "../../../ui/Field";

export function AreasPage() {
  const { workspace, updateInstitution } = useWorkspace();
  if (!workspace) return null;
  const { institution } = workspace.parameters;

  const usedBy = (areaId: string) =>
    institution.subjects.filter((subject) => subject.areaId === areaId).length;

  return (
    <MasterDetail<AreaDto>
      items={institution.areas}
      onChange={(areas) => updateInstitution({ ...institution, areas })}
      getId={(area) => area.id}
      getTitle={(area) => area.name || "Área sin nombre"}
      getMeta={(area) => `${usedBy(area.id)} materias`}
      createItem={() => ({ id: nextId(institution.areas, "area"), name: "Nueva área" })}
      addLabel="Área"
      renderDetail={(area, _index, update, remove) => (
        <div className="grid gap-4">
          <div className="flex flex-wrap items-start justify-between gap-3">
            <h3 className="text-base font-semibold tracking-tight text-ink">
              {area.name || "Área sin nombre"}
            </h3>
            <ConfirmButton
              variant="danger"
              size="sm"
              onConfirm={remove}
              confirmTitle="Eliminar área"
              confirmMessage={`Se eliminará el área "${area.name}". Las materias que la referencian quedarán con un área inexistente hasta que se corrija.`}
              confirmLabel="Eliminar área"
            >
              <Trash2 className="size-3.5" aria-hidden="true" />
              Eliminar área
            </ConfirmButton>
          </div>
          <Field label="Nombre">
            <input
              className={inputClass}
              value={area.name}
              onChange={(event) => update({ name: event.target.value })}
            />
          </Field>
          <p className="text-xs leading-relaxed text-ink-faint">
            La usan {usedBy(area.id)} materias.
          </p>
        </div>
      )}
    />
  );
}
