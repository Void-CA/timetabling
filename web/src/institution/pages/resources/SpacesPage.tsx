import { nextId, splitList } from "../../lib";
import { MasterDetail } from "../../shared/MasterDetail";
import type { SpaceDto } from "../../types";
import { useWorkspace } from "../../WorkspaceContext";
import { AvailabilityEditor } from "../../components/AvailabilityEditor";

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
        <div className="detail-form">
          <div className="detail-heading">
            <h3>{space.name || "Espacio sin nombre"}</h3>
            <button type="button" className="danger-button" onClick={remove}>
              Eliminar espacio
            </button>
          </div>

          <div className="field-grid">
            <label className="field">
              <span>Nombre</span>
              <input
                value={space.name}
                onChange={(event) => update({ name: event.target.value })}
              />
            </label>
            <label className="field">
              <span>Capacidad</span>
              <input
                type="number"
                min={1}
                value={space.capacity}
                onChange={(event) => update({ capacity: Number(event.target.value) })}
              />
            </label>
          </div>

          <label className="field">
            <span>Tags / características</span>
            <input
              placeholder="aula, proyector, lab"
              value={space.tags.join(", ")}
              onChange={(event) => update({ tags: splitList(event.target.value) })}
            />
          </label>

          <AvailabilityEditor
            windows={space.availability}
            onChange={(availability) => update({ availability })}
          />
        </div>
      )}
    />
  );
}
