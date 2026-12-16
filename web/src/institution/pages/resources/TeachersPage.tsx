import { areaName, nextId } from "../../lib";
import { MasterDetail } from "../../shared/MasterDetail";
import type { TeacherDto } from "../../types";
import { useWorkspace } from "../../WorkspaceContext";
import { AvailabilityEditor } from "../../components/AvailabilityEditor";

export function TeachersPage() {
  const { workspace, updateInstitution } = useWorkspace();
  if (!workspace) return null;
  const { institution } = workspace.parameters;

  const toggleArea = (teacher: TeacherDto, areaId: string, checked: boolean) =>
    checked
      ? [...teacher.areas, areaId]
      : teacher.areas.filter((area) => area !== areaId);

  return (
    <MasterDetail<TeacherDto>
      items={institution.teachers}
      onChange={(teachers) => updateInstitution({ ...institution, teachers })}
      getId={(teacher) => teacher.id}
      getTitle={(teacher) => teacher.name || "Docente sin nombre"}
      getMeta={(teacher) =>
        `${teacher.areas.map((id) => areaName(institution, id)).join(", ") || "sin áreas"}${
          teacher.maxWeeklyPeriods ? ` · tope ${teacher.maxWeeklyPeriods}` : ""
        }`
      }
      createItem={() => ({
        id: nextId(institution.teachers, "docente"),
        name: "Nuevo docente",
        areas: institution.areas[0] ? [institution.areas[0].id] : [],
        availability: null,
        maxWeeklyPeriods: null,
      })}
      addLabel="Docente"
      renderDetail={(teacher, _index, update, remove) => (
        <div className="detail-form">
          <div className="detail-heading">
            <h3>{teacher.name || "Docente sin nombre"}</h3>
            <button type="button" className="danger-button" onClick={remove}>
              Eliminar docente
            </button>
          </div>

          <div className="field-grid">
            <label className="field">
              <span>Nombre</span>
              <input
                value={teacher.name}
                onChange={(event) => update({ name: event.target.value })}
              />
            </label>
            <label className="field">
              <span>Tope duro semanal (opcional)</span>
              <input
                type="number"
                min={1}
                placeholder="sin tope"
                value={teacher.maxWeeklyPeriods ?? ""}
                onChange={(event) =>
                  update({
                    maxWeeklyPeriods:
                      event.target.value === "" ? null : Number(event.target.value),
                  })
                }
              />
            </label>
          </div>

          <div className="detail-block">
            <span className="mini-label">Áreas habilitadas</span>
            <div className="area-checks">
              {institution.areas.map((area) => (
                <label className="checkbox-chip" key={area.id}>
                  <input
                    type="checkbox"
                    checked={teacher.areas.includes(area.id)}
                    onChange={(event) =>
                      update({ areas: toggleArea(teacher, area.id, event.target.checked) })
                    }
                  />
                  {area.name}
                </label>
              ))}
            </div>
          </div>

          <AvailabilityEditor
            windows={teacher.availability}
            onChange={(availability) => update({ availability })}
          />
        </div>
      )}
    />
  );
}
