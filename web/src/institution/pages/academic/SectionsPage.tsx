import { useEffect, useState } from "react";
import { groupLabel, nextId, sectionLabel, splitList, teacherName } from "../../lib";
import { MasterDetail } from "../../shared/MasterDetail";
import type { SectionDto } from "../../types";
import { useWorkspace } from "../../WorkspaceContext";

export function SectionsPage() {
  const { workspace, updateInstitution } = useWorkspace();
  if (!workspace) return null;
  const { institution } = workspace.parameters;

  return (
    <MasterDetail<SectionDto>
      items={institution.sections}
      onChange={(sections) => updateInstitution({ ...institution, sections })}
      getId={(section) => section.id}
      getTitle={(section) => sectionLabel(institution, section.id)}
      getMeta={(section) =>
        `${section.weeklyPeriods} períodos · ${
          section.teacherId ? teacherName(institution, section.teacherId) : "docente abierto"
        }`
      }
      createItem={() => ({
        id: nextId(institution.sections, "seccion"),
        subjectId: institution.subjects[0]?.id ?? "",
        studentGroupIds: institution.studentGroups[0] ? [institution.studentGroups[0].id] : [],
        irregularStudents: 0,
        weeklyPeriods: 4,
        teacherId: null,
        requiredTags: [],
        sessionLayoutOverride: null,
        allowSameDaySessions: false,
        exceptionReason: null,
      })}
      addLabel="Sección"
      renderDetail={(section, _index, update, remove) => {
        const toggleGroup = (groupId: string, checked: boolean) => {
          update({
            studentGroupIds: checked
              ? [...section.studentGroupIds, groupId]
              : section.studentGroupIds.filter((id) => id !== groupId),
          });
        };

        return (
          <div className="detail-form">
            <div className="detail-heading">
              <h3>{sectionLabel(institution, section.id)}</h3>
              <button type="button" className="danger-button" onClick={remove}>
                Eliminar sección
              </button>
            </div>

            <div className="field-grid">
              <label className="field">
                <span>Materia</span>
                <select
                  value={section.subjectId}
                  onChange={(event) => update({ subjectId: event.target.value })}
                >
                  {institution.subjects.map((subject) => (
                    <option key={subject.id} value={subject.id}>
                      {subject.name}
                    </option>
                  ))}
                </select>
              </label>
              <label className="field">
                <span>Docente</span>
                <select
                  value={section.teacherId ?? ""}
                  onChange={(event) =>
                    update({ teacherId: event.target.value === "" ? null : event.target.value })
                  }
                >
                  <option value="">Cualquiera habilitado</option>
                  {institution.teachers.map((teacher) => (
                    <option key={teacher.id} value={teacher.id}>
                      {teacher.name}
                    </option>
                  ))}
                </select>
              </label>
              <label className="field">
                <span>Carga semanal (períodos)</span>
                <input
                  type="number"
                  min={1}
                  value={section.weeklyPeriods}
                  onChange={(event) =>
                    update({ weeklyPeriods: Number(event.target.value) })
                  }
                />
              </label>
              <label className="field">
                <span>Alumnos irregulares</span>
                <input
                  type="number"
                  min={0}
                  value={section.irregularStudents}
                  onChange={(event) =>
                    update({ irregularStudents: Number(event.target.value) })
                  }
                />
              </label>
            </div>

            <div className="detail-block">
              <span className="mini-label">Grupos inscriptos</span>
              <div className="group-checks">
                {institution.studentGroups.map((group) => (
                  <label className="checkbox-chip" key={group.id}>
                    <input
                      type="checkbox"
                      checked={section.studentGroupIds.includes(group.id)}
                      onChange={(event) => toggleGroup(group.id, event.target.checked)}
                    />
                    {groupLabel(institution, group.id)}
                  </label>
                ))}
              </div>
            </div>

            <div className="field-grid">
              <label className="field">
                <span>Tags requeridos</span>
                <input
                  placeholder="aula, proyector"
                  value={section.requiredTags.join(", ")}
                  onChange={(event) => update({ requiredTags: splitList(event.target.value) })}
                />
              </label>
              <LayoutOverrideInput
                value={section.sessionLayoutOverride}
                onChange={(layout) => update({ sessionLayoutOverride: layout })}
              />
            </div>

            <div className="detail-block">
              <label className="checkbox-label">
                <input
                  type="checkbox"
                  checked={section.allowSameDaySessions}
                  onChange={(event) =>
                    update({ allowSameDaySessions: event.target.checked })
                  }
                />
                Permitir más de una sesión el mismo día (excepción)
              </label>
              <label className="field">
                <span>Motivo de la excepción</span>
                <input
                  placeholder="ej. taller de dibujo"
                  value={section.exceptionReason ?? ""}
                  onChange={(event) =>
                    update({
                      exceptionReason: event.target.value === "" ? null : event.target.value,
                    })
                  }
                />
              </label>
            </div>
          </div>
        );
      }}
    />
  );
}

function LayoutOverrideInput({
  value,
  onChange,
}: {
  value: number[] | null;
  onChange: (layout: number[] | null) => void;
}) {
  const [text, setText] = useState(value?.join(", ") ?? "");

  useEffect(() => {
    setText(value?.join(", ") ?? "");
  }, [value]);

  const commit = () => {
    const trimmed = text.trim();
    if (!trimmed) {
      onChange(null);
      return;
    }
    const parts = trimmed.split(/[\s,]+/).filter(Boolean).map(Number);
    if (parts.length > 0 && parts.every((part) => Number.isInteger(part))) {
      onChange(parts);
    } else {
      setText(value?.join(", ") ?? "");
    }
  };

  return (
    <label className="field">
      <span>Layout de sesiones (override)</span>
      <input
        placeholder="por defecto"
        value={text}
        onChange={(event) => setText(event.target.value)}
        onBlur={commit}
        onKeyDown={(event) => {
          if (event.key === "Enter") {
            event.preventDefault();
            commit();
          }
        }}
      />
    </label>
  );
}
