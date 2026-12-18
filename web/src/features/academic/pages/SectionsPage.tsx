import { useEffect, useState } from "react";
import { Trash2, WandSparkles } from "lucide-react";
import { groupLabel, nextId, sectionLabel, splitList, teacherName } from "../../../workspace/format";
import { generateSections } from "../../../workspace/api";
import { GenerationPreview, PreviewNotice } from "../../../shared/GenerationPreview";
import { MasterDetail } from "../../../shared/MasterDetail";
import type { GenerationPreviewDto, SectionDto } from "../../../workspace/types";
import { useWorkspace } from "../../../workspace/WorkspaceContext";
import { Button } from "../../../ui/Button";
import {
  Field,
  checkboxChipClass,
  checkboxLabelClass,
  fieldGridClass,
  inputClass,
  selectClass,
} from "../../../ui/Field";

export function SectionsPage() {
  const { workspace, updateInstitution, replaceWorkspace } = useWorkspace();
  const [preview, setPreview] = useState<GenerationPreviewDto | null>(null);
  const [busy, setBusy] = useState(false);
  const [notice, setNotice] = useState<{ tone: "neutral" | "danger" | "success"; text: string } | null>(
    null,
  );

  if (!workspace) return null;
  const { institution } = workspace.parameters;
  const linkedCohorts = institution.cohorts.filter(
    (cohort) => cohort.studyPlanId && cohort.level,
  );

  const runGeneration = async (dryRun: boolean) => {
    setBusy(true);
    setNotice(null);
    try {
      const response = await generateSections({
        expectedRevision: workspace.revision,
        dryRun,
      });
      setPreview(response.preview);
      if (!dryRun) {
        replaceWorkspace(response.workspace);
        setPreview(null);
        setNotice({
          tone: "success",
          text: `Se aplicaron ${response.preview.changes.length} cambio${response.preview.changes.length === 1 ? "" : "s"} en las secciones.`,
        });
      }
    } catch (cause) {
      setNotice({
        tone: "danger",
        text: cause instanceof Error ? cause.message : "No se pudieron generar las secciones.",
      });
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="grid gap-5">
      <section className="grid gap-3 rounded-xl border border-line bg-surface-soft p-4">
        <div className="flex flex-wrap items-start justify-between gap-3">
          <div className="grid gap-1">
            <h3 className="text-sm font-semibold tracking-tight text-ink">
              Generación automática de secciones
            </h3>
            <p className="text-xs leading-relaxed text-ink-muted">
              Crea una sección por cohorte y materia del nivel según el plan de estudios; las
              entradas con “dividir por grupo” generan una sección por grupo. Conserva docente y
              excepciones ya configurados.
            </p>
          </div>
          <Button
            variant="primary"
            size="sm"
            disabled={busy || linkedCohorts.length === 0}
            onClick={() => void runGeneration(true)}
          >
            <WandSparkles className="size-3.5" aria-hidden="true" />
            Previsualizar
          </Button>
        </div>

        {linkedCohorts.length === 0 ? (
          <PreviewNotice>
            No hay cohortes vinculadas a un plan y nivel. Configurá Planes de estudio y Cohortes, o
            generá primero los grupos.
          </PreviewNotice>
        ) : null}

        {notice ? <PreviewNotice tone={notice.tone}>{notice.text}</PreviewNotice> : null}
        {preview ? <GenerationPreview preview={preview} /> : null}
        {preview && preview.changes.length > 0 ? (
          <div className="flex justify-end">
            <Button
              variant="primary"
              size="sm"
              disabled={busy}
              onClick={() => void runGeneration(false)}
            >
              Aplicar cambios
            </Button>
          </div>
        ) : null}
      </section>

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
          <div className="grid gap-4">
            <div className="flex flex-wrap items-start justify-between gap-3">
              <h3 className="text-base font-semibold tracking-tight text-ink">
                {sectionLabel(institution, section.id)}
              </h3>
              <Button variant="danger" size="sm" onClick={remove}>
                <Trash2 className="size-3.5" aria-hidden="true" />
                Eliminar sección
              </Button>
            </div>

            <div className={fieldGridClass}>
              <Field label="Materia">
                <select
                  className={selectClass}
                  value={section.subjectId}
                  onChange={(event) => update({ subjectId: event.target.value })}
                >
                  {institution.subjects.map((subject) => (
                    <option key={subject.id} value={subject.id}>
                      {subject.name}
                    </option>
                  ))}
                </select>
              </Field>
              <Field label="Docente">
                <select
                  className={selectClass}
                  value={section.teacherId ?? ""}
                  onChange={(event) =>
                    update({
                      teacherId: event.target.value === "" ? null : event.target.value,
                    })
                  }
                >
                  <option value="">Cualquiera habilitado</option>
                  {institution.teachers.map((teacher) => (
                    <option key={teacher.id} value={teacher.id}>
                      {teacher.name}
                    </option>
                  ))}
                </select>
              </Field>
              <Field label="Carga semanal (períodos)">
                <input
                  className={inputClass}
                  type="number"
                  min={1}
                  value={section.weeklyPeriods}
                  onChange={(event) =>
                    update({ weeklyPeriods: Number(event.target.value) })
                  }
                />
              </Field>
              <Field label="Alumnos irregulares">
                <input
                  className={inputClass}
                  type="number"
                  min={0}
                  value={section.irregularStudents}
                  onChange={(event) =>
                    update({ irregularStudents: Number(event.target.value) })
                  }
                />
              </Field>
            </div>

            <div className="grid gap-2">
              <span className="text-[11px] font-semibold uppercase tracking-[0.12em] text-ink-faint">
                Grupos inscriptos
              </span>
              <div className="flex flex-wrap gap-1.5">
                {institution.studentGroups.map((group) => (
                  <label className={checkboxChipClass} key={group.id}>
                    <input
                      className="size-3.5"
                      type="checkbox"
                      checked={section.studentGroupIds.includes(group.id)}
                      onChange={(event) => toggleGroup(group.id, event.target.checked)}
                    />
                    {groupLabel(institution, group.id)}
                  </label>
                ))}
              </div>
            </div>

            <div className={fieldGridClass}>
              <Field label="Tags requeridos">
                <input
                  className={inputClass}
                  placeholder="aula, proyector"
                  value={section.requiredTags.join(", ")}
                  onChange={(event) => update({ requiredTags: splitList(event.target.value) })}
                />
              </Field>
              <LayoutOverrideInput
                value={section.sessionLayoutOverride}
                onChange={(layout) => update({ sessionLayoutOverride: layout })}
              />
            </div>

            <div className="grid gap-3 border-t border-line pt-4">
              <label className={checkboxLabelClass}>
                <input
                  className="mt-0.5 size-3.5"
                  type="checkbox"
                  checked={section.allowSameDaySessions}
                  onChange={(event) =>
                    update({ allowSameDaySessions: event.target.checked })
                  }
                />
                Permitir más de una sesión el mismo día (excepción)
              </label>
              <Field label="Motivo de la excepción">
                <input
                  className={inputClass}
                  placeholder="ej. taller de dibujo"
                  value={section.exceptionReason ?? ""}
                  onChange={(event) =>
                    update({
                      exceptionReason: event.target.value === "" ? null : event.target.value,
                    })
                  }
                />
              </Field>
            </div>
          </div>
        );
      }}
      />
    </div>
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
    <Field label="Layout de sesiones (override)">
      <input
        className={inputClass}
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
    </Field>
  );
}
