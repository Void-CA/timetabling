import { Plus, Trash2 } from "lucide-react";
import { nextId, programName, splitList } from "../../../workspace/format";
import { MasterDetail } from "../../../shared/MasterDetail";
import type { InstitutionDto, ProgramDto, StudyPlanDto } from "../../../workspace/types";
import { useWorkspace } from "../../../workspace/WorkspaceContext";
import { Button } from "../../../ui/Button";
import {
  Field,
  checkboxLabelClass,
  compactInputClass,
  compactSelectClass,
  fieldGridClass,
  inputClass,
  selectClass,
} from "../../../ui/Field";

export function StudyPlansPage() {
  const { workspace, updateInstitution } = useWorkspace();
  if (!workspace) return null;
  const { institution } = workspace.parameters;

  return (
    <div className="grid gap-6">
      <ProgramsSection institution={institution} updateInstitution={updateInstitution} />
      <section className="grid gap-3 border-t border-line pt-5">
        <div className="grid gap-1">
          <h3 className="text-sm font-semibold tracking-tight text-ink">Planes de estudio</h3>
          <p className="text-xs leading-relaxed text-ink-muted">
            Cada plan define niveles genéricos y las materias que se cursan en cada nivel. Las
            cohortes vinculadas a un plan y nivel generan secciones automáticamente.
          </p>
          {institution.programs.length === 0 ? (
            <p className="text-xs text-warning">
              Agregá al menos un programa antes de crear planes de estudio.
            </p>
          ) : null}
        </div>
        <MasterDetail<StudyPlanDto>
          items={institution.studyPlans}
          onChange={(studyPlans) => updateInstitution({ ...institution, studyPlans })}
          getId={(plan) => plan.id}
          getTitle={(plan) => plan.name || "Plan sin nombre"}
          getMeta={(plan) =>
            `${plan.programId ? programName(institution, plan.programId) : "sin programa"} · ${plan.levels.length} niveles · ${
              institution.curriculum.filter((entry) => entry.studyPlanId === plan.id).length
            } materias`
          }
          createItem={() => ({
            id: nextId(institution.studyPlans, "plan"),
            programId: institution.programs[0]?.id ?? "",
            name: "Nuevo plan",
            levels: ["Nivel 1"],
          })}
          addLabel="Plan de estudios"
          renderDetail={(plan, _index, update, remove) => {
            const entries = institution.curriculum
              .map((entry, index) => ({ entry, index }))
              .filter(({ entry }) => entry.studyPlanId === plan.id);

            return (
              <div className="grid gap-4">
                <div className="flex flex-wrap items-start justify-between gap-3">
                  <h3 className="text-base font-semibold tracking-tight text-ink">
                    {plan.name || "Plan sin nombre"}
                  </h3>
                  <Button variant="danger" size="sm" onClick={remove}>
                    <Trash2 className="size-3.5" aria-hidden="true" />
                    Eliminar plan
                  </Button>
                </div>

                <div className={fieldGridClass}>
                  <Field label="Nombre">
                    <input
                      className={inputClass}
                      value={plan.name}
                      onChange={(event) => update({ name: event.target.value })}
                    />
                  </Field>
                  <Field label="Programa">
                    <select
                      className={selectClass}
                      value={plan.programId}
                      onChange={(event) => update({ programId: event.target.value })}
                    >
                      {institution.programs.length === 0 ? (
                        <option value="">Sin programas</option>
                      ) : null}
                      {institution.programs.map((program) => (
                        <option key={program.id} value={program.id}>
                          {program.name}
                        </option>
                      ))}
                    </select>
                  </Field>
                </div>

                <div className="grid gap-2">
                  <div className="flex items-center justify-between gap-2">
                    <span className="text-[11px] font-semibold uppercase tracking-[0.12em] text-ink-faint">
                      Niveles
                    </span>
                    <Button
                      variant="soft"
                      size="xs"
                      onClick={() =>
                        update({
                          levels: [...plan.levels, `Nivel ${plan.levels.length + 1}`],
                        })
                      }
                    >
                      <Plus className="size-3" aria-hidden="true" />
                      Nivel
                    </Button>
                  </div>
                  <div className="grid gap-1.5">
                    {plan.levels.map((level, levelIndex) => (
                      <div className="flex items-center gap-2" key={levelIndex}>
                        <span className="w-8 shrink-0 text-center text-[11px] text-ink-faint">
                          #{levelIndex + 1}
                        </span>
                        <input
                          className={compactInputClass}
                          value={level}
                          onChange={(event) => {
                            const levels = [...plan.levels];
                            levels[levelIndex] = event.target.value;
                            update({ levels });
                          }}
                        />
                        <Button
                          variant="ghostDanger"
                          size="iconSm"
                          aria-label="Quitar nivel"
                          disabled={plan.levels.length <= 1}
                          onClick={() =>
                            update({
                              levels: plan.levels.filter(
                                (_, index) => index !== levelIndex,
                              ),
                            })
                          }
                        >
                          <Trash2 className="size-3.5" aria-hidden="true" />
                        </Button>
                      </div>
                    ))}
                  </div>
                </div>

                <div className="grid gap-2 border-t border-line pt-4">
                  <div className="flex flex-wrap items-center justify-between gap-2">
                    <span className="text-[11px] font-semibold uppercase tracking-[0.12em] text-ink-faint">
                      Materias por nivel ({entries.length})
                    </span>
                    <Button
                      variant="soft"
                      size="xs"
                      disabled={institution.subjects.length === 0}
                      onClick={() => {
                        const first = institution.subjects[0];
                        if (!first) return;
                        updateInstitution({
                          ...institution,
                          curriculum: [
                            ...institution.curriculum,
                            {
                              studyPlanId: plan.id,
                              level: 1,
                              subjectId: first.id,
                              weeklyPeriods: 4,
                              requiredTags: [],
                              splitByGroup: false,
                            },
                          ],
                        });
                      }}
                    >
                      <Plus className="size-3" aria-hidden="true" />
                      Materia
                    </Button>
                  </div>

                  {institution.subjects.length === 0 ? (
                    <p className="text-xs text-ink-faint">
                      Agregá materias en la pestaña Materias para armar el plan.
                    </p>
                  ) : entries.length === 0 ? (
                    <p className="text-xs text-ink-faint">Este plan todavía no tiene materias.</p>
                  ) : (
                    <div className="grid gap-2">
                      {entries.map(({ entry, index }) => (
                        <div
                          className="grid gap-2 rounded-xl border border-line bg-surface-soft p-3 md:grid-cols-[76px_minmax(120px,1fr)_84px] md:items-end"
                          key={index}
                        >
                          <Field label="Nivel">
                            <select
                              className={compactSelectClass}
                              value={Math.min(entry.level, Math.max(plan.levels.length, 1))}
                              onChange={(event) => {
                                const next = [...institution.curriculum];
                                next[index] = {
                                  ...entry,
                                  level: Number(event.target.value),
                                };
                                updateInstitution({ ...institution, curriculum: next });
                              }}
                            >
                              {plan.levels.map((_, levelIndex) => (
                                <option key={levelIndex} value={levelIndex + 1}>
                                  {levelIndex + 1}
                                </option>
                              ))}
                            </select>
                          </Field>
                          <Field label="Materia">
                            <select
                              className={compactSelectClass}
                              value={entry.subjectId}
                              onChange={(event) => {
                                const next = [...institution.curriculum];
                                next[index] = { ...entry, subjectId: event.target.value };
                                updateInstitution({ ...institution, curriculum: next });
                              }}
                            >
                              {institution.subjects.map((subject) => (
                                <option key={subject.id} value={subject.id}>
                                  {subject.name}
                                </option>
                              ))}
                            </select>
                          </Field>
                          <Field label="Períodos">
                            <input
                              className={compactInputClass}
                              type="number"
                              min={1}
                              value={entry.weeklyPeriods}
                              onChange={(event) => {
                                const next = [...institution.curriculum];
                                next[index] = {
                                  ...entry,
                                  weeklyPeriods: Number(event.target.value),
                                };
                                updateInstitution({ ...institution, curriculum: next });
                              }}
                            />
                          </Field>
                          <div className="grid gap-2 md:col-span-2">
                            <Field label="Tags requeridos (coma)">
                              <input
                                className={compactInputClass}
                                placeholder="aula, proyector"
                                value={entry.requiredTags.join(", ")}
                                onChange={(event) => {
                                  const next = [...institution.curriculum];
                                  next[index] = {
                                    ...entry,
                                    requiredTags: splitList(event.target.value),
                                  };
                                  updateInstitution({ ...institution, curriculum: next });
                                }}
                              />
                            </Field>
                            <label className={checkboxLabelClass}>
                              <input
                                className="mt-0.5 size-3.5"
                                type="checkbox"
                                checked={entry.splitByGroup}
                                onChange={(event) => {
                                  const next = [...institution.curriculum];
                                  next[index] = {
                                    ...entry,
                                    splitByGroup: event.target.checked,
                                  };
                                  updateInstitution({ ...institution, curriculum: next });
                                }}
                              />
                              Dividir en una sección por grupo (en vez de una por cohorte)
                            </label>
                          </div>
                          <div className="flex justify-end md:col-span-1">
                            <Button
                              variant="ghostDanger"
                              size="iconSm"
                              aria-label="Quitar materia del plan"
                              onClick={() =>
                                updateInstitution({
                                  ...institution,
                                  curriculum: institution.curriculum.filter(
                                    (_, itemIndex) => itemIndex !== index,
                                  ),
                                })
                              }
                            >
                              <Trash2 className="size-3.5" aria-hidden="true" />
                            </Button>
                          </div>
                        </div>
                      ))}
                    </div>
                  )}
                </div>
              </div>
            );
          }}
        />
      </section>
    </div>
  );
}

function ProgramsSection({
  institution,
  updateInstitution,
}: {
  institution: InstitutionDto;
  updateInstitution: (institution: InstitutionDto) => void;
}) {
  const updateProgram = (id: string, patch: Partial<ProgramDto>) => {
    updateInstitution({
      ...institution,
      programs: institution.programs.map((program) =>
        program.id === id ? { ...program, ...patch } : program,
      ),
    });
  };

  return (
    <section className="grid gap-3">
      <div className="flex flex-wrap items-start justify-between gap-2">
        <div className="grid gap-1">
          <h3 className="text-sm font-semibold tracking-tight text-ink">Programas</h3>
          <p className="text-xs leading-relaxed text-ink-muted">
            Agrupación superior de planes (carrera, ciclo, nivel formativo). El código se usa en
            importaciones y referencias.
          </p>
        </div>
        <Button
          variant="soft"
          size="sm"
          onClick={() =>
            updateInstitution({
              ...institution,
              programs: [
                ...institution.programs,
                {
                  id: nextId(institution.programs, "programa"),
                  name: "Nuevo programa",
                },
              ],
            })
          }
        >
          <Plus className="size-3.5" aria-hidden="true" />
          Programa
        </Button>
      </div>

      {institution.programs.length === 0 ? (
        <p className="text-xs text-ink-faint">Todavía no hay programas.</p>
      ) : (
        <div className="grid gap-2">
          {institution.programs.map((program) => (
            <div
              className="flex flex-wrap items-center gap-2 rounded-xl border border-line bg-surface-soft px-3 py-2"
              key={program.id}
            >
              <code className="rounded bg-surface px-1.5 py-0.5 text-[11px] text-ink-muted">
                {program.id}
              </code>
              <input
                className="h-8 min-w-[160px] flex-1 rounded-md border border-line bg-surface px-2 text-xs text-ink"
                value={program.name}
                onChange={(event) => updateProgram(program.id, { name: event.target.value })}
              />
              <span className="text-[11px] text-ink-faint">
                {institution.studyPlans.filter((plan) => plan.programId === program.id).length}{" "}
                planes
              </span>
              <Button
                variant="ghostDanger"
                size="iconSm"
                aria-label="Eliminar programa"
                onClick={() =>
                  updateInstitution({
                    ...institution,
                    programs: institution.programs.filter((item) => item.id !== program.id),
                  })
                }
              >
                <Trash2 className="size-3.5" aria-hidden="true" />
              </Button>
            </div>
          ))}
        </div>
      )}
    </section>
  );
}
