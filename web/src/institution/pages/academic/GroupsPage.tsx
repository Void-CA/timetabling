import { groupLabel, nextId } from "../../lib";
import { MasterDetail } from "../../shared/MasterDetail";
import type { StudentGroupDto } from "../../types";
import { useWorkspace } from "../../WorkspaceContext";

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
        <div className="detail-form">
          <div className="detail-heading">
            <h3>{groupLabel(institution, group.id)}</h3>
            <button type="button" className="danger-button" onClick={remove}>
              Eliminar grupo
            </button>
          </div>
          <div className="field-grid">
            <label className="field">
              <span>Cohorte</span>
              <select
                value={group.cohortId}
                onChange={(event) => update({ cohortId: event.target.value })}
              >
                {institution.cohorts.map((cohort) => (
                  <option key={cohort.id} value={cohort.id}>
                    {cohort.name}
                  </option>
                ))}
              </select>
            </label>
            <label className="field">
              <span>Tamaño</span>
              <input
                type="number"
                min={1}
                value={group.size}
                onChange={(event) => update({ size: Number(event.target.value) })}
              />
            </label>
          </div>
          <p className="detail-meta">
            Unidad atómica de estudiantes para matrícula y solapes.
          </p>
        </div>
      )}
    />
  );
}
