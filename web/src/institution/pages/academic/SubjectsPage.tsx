import { areaName, nextId } from "../../lib";
import { MasterDetail } from "../../shared/MasterDetail";
import type { SubjectDto } from "../../types";
import { useWorkspace } from "../../WorkspaceContext";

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
      getMeta={(subject) => areaName(institution, subject.areaId)}
      createItem={() => ({
        id: nextId(institution.subjects, "materia"),
        name: "Nueva materia",
        areaId: institution.areas[0]?.id ?? "",
      })}
      addLabel="Materia"
      renderDetail={(subject, _index, update, remove) => (
        <div className="detail-form">
          <div className="detail-heading">
            <h3>{subject.name || "Materia sin nombre"}</h3>
            <button type="button" className="danger-button" onClick={remove}>
              Eliminar materia
            </button>
          </div>
          <div className="field-grid">
            <label className="field">
              <span>Nombre</span>
              <input
                value={subject.name}
                onChange={(event) => update({ name: event.target.value })}
              />
            </label>
            <label className="field">
              <span>Área principal</span>
              <select
                value={subject.areaId}
                onChange={(event) => update({ areaId: event.target.value })}
              >
                {institution.areas.map((area) => (
                  <option key={area.id} value={area.id}>
                    {area.name}
                  </option>
                ))}
              </select>
            </label>
          </div>
          <p className="detail-meta">
            La habilitación docente se valida por esta área principal.
          </p>
        </div>
      )}
    />
  );
}
