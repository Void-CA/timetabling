import { useState } from "react";
import { ArrowRight, ChevronDown, ChevronUp, Plus, WandSparkles } from "lucide-react";
import { generateGroups } from "../../../workspace/api";
import { GenerationPreview, PreviewNotice } from "../../../shared/GenerationPreview";
import { groupLayout, subjectName, teacherName } from "../../../workspace/format";
import { SPACE_KINDS, spaceKindLabel } from "../../../workspace/spaceKinds";
import type { GenerationPreviewDto, GroupDto, SpaceKind } from "../../../workspace/types";
import { useWorkspace } from "../../../workspace/WorkspaceContext";
import { Badge } from "../../../ui/Badge";
import { Button } from "../../../ui/Button";
import { ConfirmButton } from "../../../ui/ConfirmButton";
import { NumberInput } from "../../../ui/NumberInput";
import {
  Field,
  checkboxLabelClass,
  compactSelectClass,
  inputClass,
  selectClass,
} from "../../../ui/Field";
import { panelClass } from "../../../ui/Panel";
import { cx } from "../../../ui/cx";

interface GroupsStepProps {
  onNext: () => void;
  onBack: () => void;
}

type Notice = { tone: "neutral" | "danger" | "success"; text: string };

function parseLayout(value: string): number[] | null {
  const trimmed = value.trim();
  if (!trimmed) return null;
  const numbers = trimmed
    .split(/[+,\s]+/)
    .map((item) => Number(item))
    .filter((item) => Number.isFinite(item) && item > 0);
  return numbers.length > 0 ? numbers : null;
}

function occupancyBadge(status: string | undefined) {
  if (status === "overCapacity") return { tone: "danger" as const, label: "Sobrecupo real" };
  if (status === "underCapacity") return { tone: "warning" as const, label: "Subocupado" };
  if (status === "balanced") return { tone: "success" as const, label: "Inscripción balanceada" };
  return null;
}

export function GroupsStep({ onNext, onBack }: GroupsStepProps) {
  const { workspace, updateInstitution, replaceWorkspace } = useWorkspace();
  const [preview, setPreview] = useState<GenerationPreviewDto | null>(null);
  const [busy, setBusy] = useState<"preview" | "apply" | null>(null);
  const [notice, setNotice] = useState<Notice | null>(null);
  const [shiftFilter, setShiftFilter] = useState("all");
  const [expandedId, setExpandedId] = useState<string | null>(null);

  if (!workspace) return null;
  const { institution } = workspace.parameters;
  const validation = workspace.results.validation;
  const occupancyByGroup = new Map(
    (workspace.results.evaluation.occupancy ?? []).map((item) => [item.groupId, item]),
  );
  const shifts = Array.from(new Set(institution.groups.map((group) => group.shift))).sort();
  const visibleGroups = institution.groups.filter(
    (group) => shiftFilter === "all" || group.shift === shiftFilter,
  );

  const setGroups = (groups: GroupDto[]) => updateInstitution({ ...institution, groups });

  const updateGroup = (id: string, patch: Partial<GroupDto>): boolean => {
    const current = institution.groups.find((group) => group.id === id);
    if (!current) return false;
    const next = { ...current, ...patch };

    if (next.year < 1 || next.year > 5) {
      setNotice({ tone: "danger", text: "El año del grupo debe estar entre 1 y 5." });
      return false;
    }
    if (next.students < 1) {
      setNotice({ tone: "danger", text: "El cupo del grupo debe ser mayor que cero." });
      return false;
    }
    if (next.weeklyPeriods < 1) {
      setNotice({ tone: "danger", text: "La carga semanal debe ser mayor que cero." });
      return false;
    }
    if (!next.subjectId) {
      setNotice({ tone: "danger", text: "El grupo debe tener una materia." });
      return false;
    }
    if (!next.shift.trim()) {
      setNotice({ tone: "danger", text: "El turno del grupo no puede estar vacío." });
      return false;
    }
    if (next.sessionLayoutOverride) {
      const valid =
        next.sessionLayoutOverride.length > 0 &&
        next.sessionLayoutOverride.every((periods) => periods >= 1 && periods <= 3) &&
        next.sessionLayoutOverride.reduce((sum, periods) => sum + periods, 0) ===
          next.weeklyPeriods;
      if (!valid) {
        setNotice({
          tone: "danger",
          text: "El layout manual debe usar sesiones de 1 a 3 períodos y sumar la carga semanal.",
        });
        return false;
      }
    }

    setNotice(null);
    setGroups(institution.groups.map((group) => (group.id === id ? next : group)));
    return true;
  };

  const runGenerate = async (dryRun: boolean) => {
    setBusy(dryRun ? "preview" : "apply");
    setNotice(null);
    try {
      const response = await generateGroups({
        expectedRevision: workspace.revision,
        dryRun,
      });
      setPreview(response.preview);
      if (dryRun) {
        setNotice({
          tone: "neutral",
          text:
            response.preview.changes.length === 0
              ? "Los grupos ya coinciden con la demanda vigente."
              : `Previsualización: ${response.preview.changes.length} cambio(s) propuesto(s).`,
        });
      } else {
        replaceWorkspace(response.workspace);
        setNotice({
          tone: "success",
          text:
            response.preview.changes.length === 0
              ? "Sin cambios: los grupos ya estaban actualizados."
              : `Grupos actualizados: ${response.preview.changes.length} cambio(s).`,
        });
      }
    } catch (cause) {
      setNotice({
        tone: "danger",
        text: cause instanceof Error ? cause.message : "No se pudieron generar los grupos.",
      });
    } finally {
      setBusy(null);
    }
  };

  const addManualGroup = () => {
    const activeEntry = institution.curriculum.find(
      (entry) => entry.term === institution.offerTerm,
    );
    const subject =
      institution.subjects.find((item) => item.id === activeEntry?.subjectId) ??
      institution.subjects[0];
    if (!subject) return;
    const year = activeEntry?.year ?? 1;
    let index = 1;
    while (
      institution.groups.some((group) => group.id === `${subject.id}-A${year}-G${index}`)
    ) {
      index += 1;
    }
    const id = `${subject.id}-A${year}-G${index}`;
    setGroups([
      ...institution.groups,
      {
        id,
        subjectId: subject.id,
        year,
        shift: "Diurno",
        students: Math.max(1, institution.maxGroupSize),
        weeklyPeriods: subject.weeklyPeriods,
        teacherId: null,
        requiredKind: subject.requiredKind,
        enrolledStudents: null,
        sessionLayoutOverride: null,
        allowSameDaySessions: false,
        exceptionReason: null,
      },
    ]);
    setExpandedId(id);
  };

  const canApply = preview !== null && preview.changes.length > 0;

  return (
    <div className="grid gap-5">
      <section className={cx(panelClass, "grid min-w-0 gap-5 p-5 sm:p-6")}>
        <div className="flex flex-wrap items-start justify-between gap-3">
          <div className="grid gap-1">
            <h3 className="text-base font-semibold tracking-tight text-ink">Grupos</h3>
            <p className="text-xs leading-relaxed text-ink-muted">
              Generá los grupos a partir de la demanda y revisá lo esencial. Los ajustes finos
              quedan ocultos hasta que los necesites.
            </p>
          </div>
          <Badge tone={validation.valid ? "success" : "warning"}>
            {institution.groups.length} grupo{institution.groups.length === 1 ? "" : "s"}
          </Badge>
        </div>

        <div className="flex flex-wrap items-center gap-2 rounded-xl border border-line bg-surface-soft p-3">
          <Button
            variant="primary"
            size="sm"
            disabled={busy !== null}
            onClick={() => void runGenerate(true)}
          >
            <WandSparkles className="size-3.5" aria-hidden="true" />
            {busy === "preview" ? "Previsualizando…" : "Previsualizar generación"}
          </Button>
          {canApply ? (
            <Button
              variant="primary"
              size="sm"
              disabled={busy !== null}
              onClick={() => void runGenerate(false)}
            >
              {busy === "apply" ? "Generando…" : "Aplicar generación"}
            </Button>
          ) : null}
          <span className="text-[11px] text-ink-faint">
            {institution.demands.length} demanda{institution.demands.length === 1 ? "" : "s"} ·
            cupo máximo {institution.maxGroupSize}
          </span>
        </div>

        {notice ? <PreviewNotice tone={notice.tone}>{notice.text}</PreviewNotice> : null}
        {preview ? <GenerationPreview preview={preview} /> : null}

        <div className="flex flex-wrap items-center justify-between gap-2">
          <div className="flex flex-wrap items-center gap-2">
            <h4 className="text-sm font-semibold text-ink">Grupos ofertados</h4>
            {shifts.length > 1 ? (
              <select
                className={compactSelectClass}
                aria-label="Filtrar por turno"
                value={shiftFilter}
                onChange={(event) => setShiftFilter(event.target.value)}
              >
                <option value="all">Todos los turnos</option>
                {shifts.map((shift) => (
                  <option key={shift} value={shift}>
                    {shift}
                  </option>
                ))}
              </select>
            ) : null}
          </div>
          <Button
            variant="soft"
            size="sm"
            disabled={institution.subjects.length === 0}
            onClick={addManualGroup}
          >
            <Plus className="size-3.5" aria-hidden="true" />
            Grupo manual
          </Button>
        </div>

        {institution.groups.length === 0 ? (
          <p className="rounded-xl border border-dashed border-line bg-surface-soft px-4 py-8 text-center text-xs text-ink-faint">
            Todavía no hay grupos. Usá «Previsualizar generación» y después «Aplicar generación».
          </p>
        ) : visibleGroups.length === 0 ? (
          <p className="rounded-xl border border-line bg-surface-soft px-4 py-6 text-center text-xs text-ink-faint">
            No hay grupos para el turno seleccionado.
          </p>
        ) : (
          <div className="grid gap-2">
            {visibleGroups.map((group) => {
              const expanded = expandedId === group.id;
              const occupancy = occupancyBadge(occupancyByGroup.get(group.id)?.status);
              return (
                <article
                  key={group.id}
                  className="rounded-xl border border-line bg-surface"
                >
                  <div className="flex flex-wrap items-center justify-between gap-3 px-3 py-2.5">
                    <div className="grid min-w-0 gap-0.5">
                      <strong className="truncate text-sm font-semibold text-ink">
                        {subjectName(institution, group.subjectId)} · {group.id}
                      </strong>
                      <span className="flex flex-wrap items-center gap-1.5 text-[11px] text-ink-faint">
                        <Badge tone="neutral">{group.shift}</Badge>
                        <span>{group.year}º año</span>
                        <span>· {group.students} estudiantes</span>
                        <span>· {groupLayout(group)?.join(" + ") ?? "layout inválido"}</span>
                        <span>· {teacherName(institution, group.teacherId)}</span>
                        <span>· {spaceKindLabel(group.requiredKind)}</span>
                        {occupancy ? <Badge tone={occupancy.tone}>{occupancy.label}</Badge> : null}
                      </span>
                    </div>
                    <Button
                      variant="ghost"
                      size="sm"
                      onClick={() => setExpandedId(expanded ? null : group.id)}
                    >
                      {expanded ? "Cerrar" : "Editar"}
                      {expanded ? (
                        <ChevronUp className="size-3.5" aria-hidden="true" />
                      ) : (
                        <ChevronDown className="size-3.5" aria-hidden="true" />
                      )}
                    </Button>
                  </div>

                  {expanded ? (
                    <div className="grid gap-3 border-t border-line px-3 py-3">
                      <div className="grid gap-3 md:grid-cols-4">
                        <Field label="Materia">
                          <select
                            className={inputClass}
                            value={group.subjectId}
                            onChange={(event) =>
                              updateGroup(group.id, { subjectId: event.target.value })
                            }
                          >
                            {institution.subjects.map((subject) => (
                              <option key={subject.id} value={subject.id}>
                                {subject.name}
                              </option>
                            ))}
                          </select>
                        </Field>
                        <Field label="Año">
                          <select
                            className={selectClass}
                            value={group.year}
                            onChange={(event) =>
                              updateGroup(group.id, { year: Number(event.target.value) })
                            }
                          >
                            {[1, 2, 3, 4, 5].map((year) => (
                              <option key={year} value={year}>
                                {year}º año
                              </option>
                            ))}
                          </select>
                        </Field>
                        <Field label="Turno">
                          <input
                            className={inputClass}
                            value={group.shift}
                            onChange={(event) =>
                              updateGroup(group.id, { shift: event.target.value })
                            }
                          />
                        </Field>
                        <Field label="Cupo">
                          <NumberInput
                            className={inputClass}
                            min={1}
                            value={group.students}
                            onValueChange={(students) => updateGroup(group.id, { students })}
                          />
                        </Field>
                        <Field label="Períodos semanales">
                          <NumberInput
                            className={inputClass}
                            min={1}
                            value={group.weeklyPeriods}
                            onValueChange={(weeklyPeriods) =>
                              updateGroup(group.id, { weeklyPeriods })
                            }
                          />
                        </Field>
                        <Field label="Docente">
                          <select
                            className={inputClass}
                            value={group.teacherId ?? ""}
                            onChange={(event) =>
                              updateGroup(group.id, { teacherId: event.target.value || null })
                            }
                          >
                            <option value="">Sin docente fijo</option>
                            {institution.teachers.map((teacher) => (
                              <option key={teacher.id} value={teacher.id}>
                                {teacher.name}
                              </option>
                            ))}
                          </select>
                        </Field>
                        <Field label="Tipo de espacio">
                          <select
                            className={selectClass}
                            value={group.requiredKind}
                            onChange={(event) =>
                              updateGroup(group.id, {
                                requiredKind: event.target.value as SpaceKind,
                              })
                            }
                          >
                            {SPACE_KINDS.map((kind) => (
                              <option key={kind.value} value={kind.value}>
                                {kind.label}
                              </option>
                            ))}
                          </select>
                        </Field>
                        <Field label="Inscriptos reales">
                          <input
                            type="number"
                            min={0}
                            className={inputClass}
                            placeholder="sin dato"
                            value={group.enrolledStudents ?? ""}
                            onChange={(event) => {
                              const raw = event.target.value.trim();
                              if (raw === "") {
                                updateGroup(group.id, { enrolledStudents: null });
                                return;
                              }
                              const value = Number(raw);
                              if (!Number.isFinite(value) || value < 0) return;
                              updateGroup(group.id, {
                                enrolledStudents: Math.floor(value),
                              });
                            }}
                          />
                        </Field>
                        <Field label="Layout manual (ej. 2+2)">
                          <input
                            key={`${group.id}:${group.weeklyPeriods}:${
                              group.sessionLayoutOverride?.join("+") ?? ""
                            }`}
                            className={inputClass}
                            placeholder="automático"
                            defaultValue={group.sessionLayoutOverride?.join("+") ?? ""}
                            onBlur={(event) =>
                              updateGroup(group.id, {
                                sessionLayoutOverride: parseLayout(event.target.value),
                              })
                            }
                          />
                        </Field>
                      </div>

                      <div className="grid gap-2 md:grid-cols-[minmax(0,1fr)_minmax(0,1fr)] md:items-end">
                        <div className="grid gap-2">
                          <label className={checkboxLabelClass}>
                            <input
                              className="mt-0.5 size-3.5"
                              type="checkbox"
                              checked={group.allowSameDaySessions}
                              onChange={(event) =>
                                updateGroup(group.id, {
                                  allowSameDaySessions: event.target.checked,
                                })
                              }
                            />
                            Permitir más de una sesión el mismo día
                          </label>
                          <input
                            className={inputClass}
                            placeholder="Motivo de la excepción (opcional)"
                            value={group.exceptionReason ?? ""}
                            onChange={(event) =>
                              updateGroup(group.id, {
                                exceptionReason: event.target.value || null,
                              })
                            }
                          />
                        </div>
                        <div className="flex justify-end">
                          <ConfirmButton
                            variant="danger"
                            size="sm"
                            onConfirm={() => {
                              setGroups(
                                institution.groups.filter((item) => item.id !== group.id),
                              );
                              setExpandedId(null);
                            }}
                            confirmTitle="Eliminar grupo"
                            confirmMessage={`Se eliminará el grupo "${group.id}". Las asignaciones del plan semanal que lo referencian quedarán huérfanas.`}
                            confirmLabel="Eliminar grupo"
                          >
                            Eliminar grupo
                          </ConfirmButton>
                        </div>
                      </div>
                    </div>
                  ) : null}
                </article>
              );
            })}
          </div>
        )}

        <div className="flex flex-wrap items-center justify-between gap-3 border-t border-line pt-4">
          <Button variant="outline" size="md" onClick={onBack}>
            Anterior
          </Button>
          <div className="flex flex-wrap items-center gap-3">
            {institution.groups.length === 0 ? (
              <span className="text-xs text-ink-faint">
                Generá al menos un grupo para continuar.
              </span>
            ) : null}
            <Button
              variant="primary"
              size="md"
              disabled={institution.groups.length === 0}
              onClick={onNext}
            >
              Continuar al horario
              <ArrowRight className="size-4" aria-hidden="true" />
            </Button>
          </div>
        </div>
      </section>
    </div>
  );
}
