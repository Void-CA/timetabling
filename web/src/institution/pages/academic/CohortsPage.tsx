import { nextId } from "../../lib";
import { MasterDetail } from "../../shared/MasterDetail";
import type { CohortDto } from "../../types";
import { useWorkspace } from "../../WorkspaceContext";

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
        <div className="detail-form">
          <div className="detail-heading">
            <h3>{cohort.name || "Cohorte sin nombre"}</h3>
            <button type="button" className="danger-button" onClick={remove}>
              Eliminar cohorte
            </button>
          </div>
          <label className="field">
            <span>Nombre</span>
            <input
              value={cohort.name}
              onChange={(event) => update({ name: event.target.value })}
            />
          </label>
          <p className="detail-meta">
            Etiqueta organizativa (carrera / año). Tiene {groupCount(cohort.id)} grupos.
          </p>
        </div>
      )}
    />
  );
}
