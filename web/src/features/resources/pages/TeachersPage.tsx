import { Trash2 } from "lucide-react";
import { areaName, nextId } from "../../../workspace/format";
import { MasterDetail } from "../../../shared/MasterDetail";
import type { TeacherDto } from "../../../workspace/types";
import { useWorkspace } from "../../../workspace/WorkspaceContext";
import { AvailabilityEditor } from "../components/AvailabilityEditor";
import { Button } from "../../../ui/Button";
import {
  Field,
  checkboxChipClass,
  fieldGridClass,
  inputClass,
} from "../../../ui/Field";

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
        <div className="grid gap-4">
          <div className="flex flex-wrap items-start justify-between gap-3">
            <h3 className="text-base font-semibold tracking-tight text-ink">
              {teacher.name || "Docente sin nombre"}
            </h3>
            <Button variant="danger" size="sm" onClick={remove}>
              <Trash2 className="size-3.5" aria-hidden="true" />
              Eliminar docente
            </Button>
          </div>

          <div className={fieldGridClass}>
            <Field label="Nombre">
              <input
                className={inputClass}
                value={teacher.name}
                onChange={(event) => update({ name: event.target.value })}
              />
            </Field>
            <Field label="Tope duro semanal (opcional)">
              <input
                className={inputClass}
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
            </Field>
          </div>

          <div className="grid gap-2">
            <span className="text-[11px] font-semibold uppercase tracking-[0.12em] text-ink-faint">
              Áreas habilitadas
            </span>
            <div className="flex flex-wrap gap-1.5">
              {institution.areas.map((area) => (
                <label className={checkboxChipClass} key={area.id}>
                  <input
                    className="size-3.5"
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
