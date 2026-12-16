import { Trash2 } from "lucide-react";
import { nextId, splitList } from "../../../workspace/format";
import { MasterDetail } from "../../../shared/MasterDetail";
import type { SpaceDto } from "../../../workspace/types";
import { useWorkspace } from "../../../workspace/WorkspaceContext";
import { AvailabilityEditor } from "../components/AvailabilityEditor";
import { Button } from "../../../ui/Button";
import { Field, fieldGridClass, inputClass } from "../../../ui/Field";

export function SpacesPage() {
  const { workspace, updateInstitution } = useWorkspace();
  if (!workspace) return null;
  const { institution } = workspace.parameters;

  return (
    <MasterDetail<SpaceDto>
      items={institution.spaces}
      onChange={(spaces) => updateInstitution({ ...institution, spaces })}
      getId={(space) => space.id}
      getTitle={(space) => space.name || "Espacio sin nombre"}
      getMeta={(space) =>
        `${space.capacity} personas${space.tags.length ? ` · ${space.tags.join(", ")}` : ""}`
      }
      createItem={() => ({
        id: nextId(institution.spaces, "espacio"),
        name: "Nuevo espacio",
        capacity: 30,
        tags: ["aula"],
        availability: null,
      })}
      addLabel="Espacio"
      renderDetail={(space, _index, update, remove) => (
        <div className="grid gap-4">
          <div className="flex flex-wrap items-start justify-between gap-3">
            <h3 className="text-base font-semibold tracking-tight text-ink">
              {space.name || "Espacio sin nombre"}
            </h3>
            <Button variant="danger" size="sm" onClick={remove}>
              <Trash2 className="size-3.5" aria-hidden="true" />
              Eliminar espacio
            </Button>
          </div>

          <div className={fieldGridClass}>
            <Field label="Nombre">
              <input
                className={inputClass}
                value={space.name}
                onChange={(event) => update({ name: event.target.value })}
              />
            </Field>
            <Field label="Capacidad">
              <input
                className={inputClass}
                type="number"
                min={1}
                value={space.capacity}
                onChange={(event) => update({ capacity: Number(event.target.value) })}
              />
            </Field>
          </div>

          <Field label="Tags / características">
            <input
              className={inputClass}
              placeholder="aula, proyector, lab"
              value={space.tags.join(", ")}
              onChange={(event) => update({ tags: splitList(event.target.value) })}
            />
          </Field>

          <AvailabilityEditor
            windows={space.availability}
            onChange={(availability) => update({ availability })}
          />
        </div>
      )}
    />
  );
}
