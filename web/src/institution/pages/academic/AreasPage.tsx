import { nextId } from "../../lib";
import { MasterDetail } from "../../shared/MasterDetail";
import type { AreaDto } from "../../types";
import { useWorkspace } from "../../WorkspaceContext";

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
        <div className="detail-form">
          <div className="detail-heading">
            <h3>{area.name || "Área sin nombre"}</h3>
            <button type="button" className="danger-button" onClick={remove}>
              Eliminar área
            </button>
          </div>
          <label className="field">
            <span>Nombre</span>
            <input
              value={area.name}
              onChange={(event) => update({ name: event.target.value })}
            />
          </label>
          <p className="detail-meta">La usan {usedBy(area.id)} materias.</p>
        </div>
      )}
    />
  );
}
