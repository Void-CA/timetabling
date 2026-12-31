import { useState } from "react";
import { ArrowRight, Download, WandSparkles } from "lucide-react";
import { navigate } from "../../../app/routes";
import { downloadOfferFile, generateGroups } from "../../../workspace/api";
import { GenerationPreview, PreviewNotice } from "../../../shared/GenerationPreview";
import { groupLayout, subjectName, teacherName } from "../../../workspace/format";
import { SPACE_KINDS } from "../../../workspace/spaceKinds";
import type { GenerationPreviewDto, GroupDto } from "../../../workspace/types";
import { useWorkspace } from "../../../workspace/WorkspaceContext";
import { Badge } from "../../../ui/Badge";
import { Button } from "../../../ui/Button";
import { ConfirmButton } from "../../../ui/ConfirmButton";
import { NumberInput } from "../../../ui/NumberInput";
import { Field, checkboxLabelClass, inputClass, selectClass } from "../../../ui/Field";
import { SectionHeading } from "../../../ui/SectionHeading";
import { PageHeading } from "../../../ui/PageHeading";
import { panelClass } from "../../../ui/Panel";
import { cx } from "../../../ui/cx";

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

export function OfferPage() {
  const { workspace, updateInstitution, replaceWorkspace } = useWorkspace();
  const [preview, setPreview] = useState<GenerationPreviewDto | null>(null);
  const [busy, setBusy] = useState<"preview" | "apply" | "export" | null>(null);
  const [notice, setNotice] = useState<Notice | null>(null);
  const [shiftFilter, setShiftFilter] = useState("all");

  if (!workspace) return null;
  const { institution } = workspace.parameters;
  const validation = workspace.results.validation;
  const occupancyByGroup = new Map(
    workspace.results.evaluation.occupancy.map((item) => [item.groupId, item]),
  );

  const setGroups = (groups: GroupDto[]) => updateInstitution({ ...institution, groups });

  const updateGroup = (id: string, patch: Partial<GroupDto>) => {
    const current = institution.groups.find((group) => group.id === id);
    if (!current) return;
    const next = { ...current, ...patch };

    if (next.students < 1) {
      setNotice({ tone: "danger", text: "El cupo del grupo debe ser mayor que cero." });
      return;
    }
    if (next.weeklyPeriods < 1 || next.weeklyPeriods > 12) {
      setNotice({ tone: "danger", text: "La carga semanal debe estar entre 1 y 12 períodos." });
      return;
    }
    if (!next.shift.trim()) {
      setNotice({ tone: "danger", text: "El turno del grupo no puede estar vacío." });
      return;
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
          text: "El layout manual debe usar sesiones de 1 a 3 períodos y sumar la carga semanal del grupo.",
        });
        return;
      }
    }

    setNotice(null);
    setGroups(institution.groups.map((group) => (group.id === id ? next : group)));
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
              ? "La oferta ya coincide con la demanda vigente."
              : `Previsualización: ${response.preview.changes.length} cambio(s) propuesto(s).`,
        });
      } else {
        replaceWorkspace(response.workspace);
        setNotice({
          tone: "success",
          text: response.preview.changes.length === 0
            ? "Sin cambios: la oferta ya estaba actualizada."
            : `Oferta actualizada: ${response.preview.changes.length} cambio(s).`,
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

  const runExport = async () => {
    setBusy("export");
    setNotice(null);
    try {
      await downloadOfferFile();
      setNotice({ tone: "success", text: "Oferta exportada en XLSX." });
    } catch (cause) {
      setNotice({
        tone: "danger",
        text: cause instanceof Error ? cause.message : "No se pudo exportar la oferta.",
      });
    } finally {
      setBusy(null);
    }
  };

  const canApply = preview !== null && preview.changes.length > 0;

  return (
    <section className="grid gap-5">
      <PageHeading
        eyebrow="04 · Oferta"
        title="Grupos"
        description="Generá la oferta desde la demanda, asigná docente y ajustá cupos, turnos y excepciones."
      />
      <div className={cx(panelClass, "grid min-w-0 gap-5 p-5 sm:p-6")}>
      <section className="grid gap-3 rounded-xl border border-line bg-surface-soft p-4">
        <SectionHeading
          title="Generar oferta desde la demanda"
          meta={`${institution.demands.length} demandas · ${institution.groups.length} grupos`}
        />
        <p className="text-xs leading-relaxed text-ink-muted">
          Cada demanda de materia y turno se reparte en grupos balanceados según el máximo
          recomendado. Se conservan docente y excepciones de los grupos existentes.
        </p>
        <div className="flex flex-wrap gap-2">
          <Button
            variant="outline"
            size="sm"
            disabled={busy !== null}
            onClick={() => void runGenerate(true)}
          >
            <WandSparkles className="size-3.5" aria-hidden="true" />
            {busy === "preview" ? "Previsualizando…" : "Previsualizar"}
          </Button>
          <Button
            variant="primary"
            size="sm"
            disabled={busy !== null || !canApply}
            onClick={() => void runGenerate(false)}
          >
            {busy === "apply" ? "Generando…" : "Aplicar generación"}
          </Button>
          <span className="mx-1 hidden h-6 w-px bg-line sm:block" />
          <Button
            variant="soft"
            size="sm"
            disabled={busy !== null}
            onClick={() => void runExport()}
          >
            <Download className="size-3.5" aria-hidden="true" />
            {busy === "export" ? "Exportando…" : "Exportar oferta XLSX"}
          </Button>
          <Button
            variant="outline"
            size="sm"
            disabled={institution.groups.length === 0}
            onClick={() => navigate({ page: "plan" })}
          >
            Ir al plan semanal
            <ArrowRight className="size-3.5" aria-hidden="true" />
          </Button>
          <Badge tone={validation.valid ? "success" : "warning"}>
            {validation.valid ? "Oferta válida" : "Con incidencias"}
          </Badge>
        </div>
        {notice ? <PreviewNotice tone={notice.tone}>{notice.text}</PreviewNotice> : null}
        {preview ? <GenerationPreview preview={preview} /> : null}
      </section>

      <section className="grid gap-3">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <h3 className="text-sm font-semibold tracking-tight text-ink">Grupos ofertados</h3>
          <div className="flex flex-wrap items-center gap-2">
          <select
            className={inputClass}
            aria-label="Filtrar grupos por turno"
            value={shiftFilter}
            onChange={(event) => setShiftFilter(event.target.value)}
          >
            <option value="all">Todos los turnos</option>
            {Array.from(new Set(institution.groups.map((group) => group.shift)))
              .sort()
              .map((shift) => (
                <option key={shift} value={shift}>
                  {shift}
                </option>
              ))}
          </select>
          <Button
            variant="soft"
            size="sm"
            disabled={institution.subjects.length === 0}
            onClick={() => {
              const subject = institution.subjects[0];
              if (!subject) return;
              let index = 1;
              while (institution.groups.some((group) => group.id === `${subject.id}-G${index}`)) {
                index += 1;
              }
              const id = `${subject.id}-G${index}`;
              setGroups([
                ...institution.groups,
                {
                  id,
                  subjectId: subject.id,
                  shift: "Diurno",
                  students: 1,
                  weeklyPeriods: subject.weeklyPeriods,
                  teacherId: null,
                  requiredKind: subject.requiredKind,
                  enrolledStudents: null,
                  sessionLayoutOverride: null,
                  allowSameDaySessions: false,
                  exceptionReason: null,
                },
              ]);
            }}
          >
            Grupo manual
          </Button>
          </div>
        </div>

        {institution.groups.length === 0 ? (
          <p className="rounded-xl border border-line bg-surface-soft px-3 py-4 text-xs text-ink-faint">
            Todavía no hay grupos. Cargá demanda y usá «Previsualizar» y «Aplicar generación».
          </p>
        ) : (
          <div className="grid gap-3">
            {institution.groups
              .filter((group) => shiftFilter === "all" || group.shift === shiftFilter)
              .map((group) => {
                const occupancy = occupancyByGroup.get(group.id);
                const occupancyBadge =
                  occupancy?.status === "overCapacity"
                    ? { tone: "danger" as const, label: "Sobrecupo real" }
                    : occupancy?.status === "underCapacity"
                      ? { tone: "warning" as const, label: "Subocupado" }
                      : occupancy?.status === "balanced"
                        ? { tone: "success" as const, label: "Inscripción balanceada" }
                        : null;
                return (
              <section
                key={group.id}
                className="grid gap-3 rounded-xl border border-line bg-surface p-3"
              >
                <header className="flex flex-wrap items-start justify-between gap-2">
                  <div className="grid gap-0.5">
                    <strong className="text-sm font-semibold text-ink">
                      {subjectName(institution, group.subjectId)} · {group.id}
                    </strong>
                    <span className="text-[11px] text-ink-faint">
                      {groupLayout(group)?.join(" + ") ?? "layout inválido"} ·{" "}
                      {teacherName(institution, group.teacherId)}
                      {occupancyBadge ? (
                        <>
                          {" "}· <Badge tone={occupancyBadge.tone}>{occupancyBadge.label}</Badge>
                        </>
                      ) : null}
                    </span>
                  </div>
                  <ConfirmButton
                    variant="ghostDanger"
                    size="sm"
                    onConfirm={() => setGroups(institution.groups.filter((item) => item.id !== group.id))}
                    confirmTitle="Eliminar grupo"
                    confirmMessage={`Se eliminará el grupo "${group.id}". Las asignaciones del plan semanal que lo referencian quedarán huérfanas.`}
                    confirmLabel="Eliminar grupo"
                  >
                    Eliminar
                  </ConfirmButton>
                </header>

                <div className="grid gap-3 md:grid-cols-4">
                  <Field label="Materia">
                    <select
                      className={inputClass}
                      value={group.subjectId}
                      onChange={(event) => updateGroup(group.id, { subjectId: event.target.value })}
                    >
                      {institution.subjects.map((subject) => (
                        <option key={subject.id} value={subject.id}>
                          {subject.name}
                        </option>
                      ))}
                    </select>
                  </Field>
                  <Field label="Turno">
                    <input
                      className={inputClass}
                      value={group.shift}
                      onChange={(event) => updateGroup(group.id, { shift: event.target.value })}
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
                      onValueChange={(weeklyPeriods) => updateGroup(group.id, { weeklyPeriods })}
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
                  <Field label="Tipo de espacio requerido">
                    <select
                      className={selectClass}
                      value={group.requiredKind}
                      onChange={(event) =>
                        updateGroup(group.id, {
                          requiredKind: event.target.value as GroupDto["requiredKind"],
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
                        updateGroup(group.id, { enrolledStudents: Math.floor(value) });
                      }}
                    />
                  </Field>
                  <Field label="Layout manual (ej. 2+2)">
                    <input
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
                  <div className="grid content-end gap-1.5">
                    <label className={checkboxLabelClass}>
                      <input
                        className="mt-0.5 size-3.5"
                        type="checkbox"
                        checked={group.allowSameDaySessions}
                        onChange={(event) =>
                          updateGroup(group.id, { allowSameDaySessions: event.target.checked })
                        }
                      />
                      Permitir sesiones el mismo día
                    </label>
                    <input
                      className={inputClass}
                      placeholder="Motivo de la excepción"
                      value={group.exceptionReason ?? ""}
                      onChange={(event) =>
                        updateGroup(group.id, { exceptionReason: event.target.value || null })
                      }
                    />
                  </div>
                </div>
              </section>
                );
              })}
          </div>
        )}
      </section>
      </div>
    </section>
  );
}
