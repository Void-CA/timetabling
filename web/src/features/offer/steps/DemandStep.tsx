import { useEffect, useState } from "react";
import { ArrowRight, Plus, Trash2 } from "lucide-react";
import { navigate } from "../../../app/routes";
import { spaceKindLabel } from "../../../workspace/spaceKinds";
import type { InstitutionDto } from "../../../workspace/types";
import { useWorkspace } from "../../../workspace/WorkspaceContext";
import { Button } from "../../../ui/Button";
import { ConfirmButton } from "../../../ui/ConfirmButton";
import { compactInputClass } from "../../../ui/Field";
import { panelClass } from "../../../ui/Panel";
import { cx } from "../../../ui/cx";
import { CommitInput } from "../components/CommitInput";
import { demandKey, demandRows, type DemandRow } from "../demand";

interface OfferStepProps {
  onNext: () => void;
}

function StudentCountInput({
  value,
  onCommit,
  ariaLabel,
}: {
  value: number | null;
  onCommit: (value: number | null) => void;
  ariaLabel: string;
}) {
  const [draft, setDraft] = useState(value === null ? "" : String(value));

  useEffect(() => {
    setDraft(value === null ? "" : String(value));
  }, [value]);

  const commit = () => {
    const trimmed = draft.trim();
    if (!trimmed) {
      if (value !== null) onCommit(null);
      return;
    }
    const parsed = Number(trimmed);
    if (!Number.isInteger(parsed) || parsed < 1) {
      setDraft(value === null ? "" : String(value));
      return;
    }
    if (parsed !== value) onCommit(parsed);
  };

  return (
    <input
      type="number"
      min={1}
      className={compactInputClass}
      aria-label={ariaLabel}
      placeholder="—"
      value={draft}
      onChange={(event) => setDraft(event.target.value)}
      onBlur={commit}
      onKeyDown={(event) => {
        if (event.key === "Enter") event.currentTarget.blur();
        if (event.key === "Escape") {
          setDraft(value === null ? "" : String(value));
          event.currentTarget.blur();
        }
      }}
    />
  );
}

export function DemandStep({ onNext }: OfferStepProps) {
  const { workspace, updateInstitution } = useWorkspace();
  const [error, setError] = useState<string | null>(null);

  if (!workspace) return null;
  const { institution } = workspace.parameters;
  const subjectById = new Map(institution.subjects.map((subject) => [subject.id, subject]));
  const activeRows = demandRows(institution);
  const activeKeys = new Set(activeRows.map((row) => demandKey(row.subjectId, row.year)));
  const activeDemands = institution.demands.filter((demand) =>
    activeKeys.has(demandKey(demand.subjectId, demand.year)),
  );
  const extraDemands = institution.demands
    .map((demand, index) => ({ demand, index }))
    .filter(({ demand }) => !activeKeys.has(demandKey(demand.subjectId, demand.year)));

  const setDemands = (demands: InstitutionDto["demands"]) =>
    updateInstitution({ ...institution, demands });

  const validateDemand = (next: InstitutionDto["demands"], index: number): boolean => {
    const demand = next[index];
    if (!demand.shift.trim()) {
      setError("El turno no puede estar vacío.");
      return false;
    }
    if (demand.students < 1) {
      setError("Los estudiantes deben ser mayores que cero.");
      return false;
    }
    if (
      next.some(
        (other, otherIndex) =>
          otherIndex !== index &&
          other.subjectId === demand.subjectId &&
          other.year === demand.year &&
          other.shift.trim() === demand.shift.trim(),
      )
    ) {
      setError("Ya hay una demanda para esa materia, año y turno.");
      return false;
    }
    return true;
  };

  const updateDemand = (
    index: number,
    patch: Partial<{ shift: string; students: number }>,
  ): boolean => {
    const next = institution.demands.map((demand, current) =>
      current === index ? { ...demand, ...patch } : demand,
    );
    next[index] = { ...next[index], shift: next[index].shift.trim() };
    if (!validateDemand(next, index)) return false;
    setError(null);
    setDemands(next);
    return true;
  };

  const addDemand = (subjectId: string, year: number, shift: string, students: number) => {
    const next = [...institution.demands, { subjectId, year, shift: shift.trim(), students }];
    const index = next.length - 1;
    if (!validateDemand(next, index)) return;
    setError(null);
    setDemands(next);
  };

  const removeDemand = (index: number) => {
    setError(null);
    setDemands(institution.demands.filter((_, current) => current !== index));
  };

  const nextShift = (row: DemandRow): string | null => {
    const used = new Set(
      institution.demands
        .filter((demand) => demand.subjectId === row.subjectId && demand.year === row.year)
        .map((demand) => demand.shift),
    );
    if (!used.has("Diurno")) return "Diurno";
    if (!used.has("Sabatino")) return "Sabatino";
    if (!used.has("Nocturno")) return "Nocturno";
    return null;
  };

  const activeSubjectIds = new Set(activeRows.map((row) => row.subjectId));
  const missingKinds = new Map<string, string[]>();
  const availableKinds = new Set(institution.spaces.map((space) => space.kind));
  for (const subject of institution.subjects) {
    if (!activeSubjectIds.has(subject.id)) continue;
    if (!availableKinds.has(subject.requiredKind)) {
      const list = missingKinds.get(subject.requiredKind) ?? [];
      if (!list.includes(subject.name)) list.push(subject.name);
      missingKinds.set(subject.requiredKind, list);
    }
  }

  const catalogReady =
    institution.programs.length > 0 && institution.curriculum.length > 0;

  return (
    <div className="grid gap-5">
      <section className={cx(panelClass, "grid min-w-0 gap-5 p-5 sm:p-6")}>
        <div className="grid gap-1">
          <h3 className="text-base font-semibold tracking-tight text-ink">Demanda</h3>
          <p className="text-xs leading-relaxed text-ink-muted">
            Las materias salen de la malla de cada carrera para el cuatrimestre seleccionado. Solo
            cargá cuántos estudiantes se esperan por materia, año y turno.
          </p>
        </div>

        {!catalogReady ? (
          <div className="grid gap-2 rounded-xl border border-warning-line bg-warning-bg p-4">
            <p className="text-sm font-semibold text-warning">
              Todavía falta configurar carreras y malla curricular.
            </p>
            <p className="text-xs leading-relaxed text-ink-muted">
              Cargá las carreras, materias y la malla en Configuración → Académico. Después volvé
              acá: la lista de materias se arma automáticamente según el cuatrimestre.
            </p>
            <div>
              <Button
                variant="outline"
                size="sm"
                onClick={() => navigate({ page: "config", tab: "academic" })}
              >
                Ir a Configuración → Académico
              </Button>
            </div>
          </div>
        ) : null}

        {error ? (
          <p
            className="rounded-lg border border-danger-line bg-danger-bg px-3 py-2 text-xs text-danger"
            role="alert"
          >
            {error}
          </p>
        ) : null}

        {catalogReady ? (
          <>
            {Array.from(missingKinds.entries()).map(([kind, subjects]) => (
              <div
                key={kind}
                className="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-warning-line bg-warning-bg px-3 py-2 text-xs text-warning"
              >
                <span>
                  No hay espacios de tipo «{spaceKindLabel(kind)}» requeridos por:{" "}
                  {subjects.join(", ")}.
                </span>
                <Button
                  variant="outline"
                  size="xs"
                  onClick={() => navigate({ page: "config", tab: "spaces" })}
                >
                  Cargar espacios
                </Button>
              </div>
            ))}

            {activeRows.length === 0 ? (
              <div className="rounded-xl border border-dashed border-line bg-surface-soft px-4 py-8 text-center">
                <p className="text-sm font-medium text-ink">
                  No hay materias en la malla para este cuatrimestre.
                </p>
                <p className="mt-1 text-xs text-ink-muted">
                  Revisá la malla en Configuración → Académico o cambiá el cuatrimestre de la
                  oferta.
                </p>
              </div>
            ) : (
              <div className="grid gap-4">
                {[1, 2, 3, 4, 5].map((year) => {
                  const rows = activeRows.filter((row) => row.year === year);
                  if (rows.length === 0) return null;
                  return (
                    <section key={year} className="grid gap-2">
                      <h4 className="text-sm font-semibold text-ink">
                        {year}º año
                        <span className="ml-2 text-[11px] font-normal text-ink-faint">
                          {rows.length} materia{rows.length === 1 ? "" : "s"} en este cuatrimestre
                        </span>
                      </h4>
                      <div className="grid gap-2">
                        {rows.map((row) => {
                          const subject = subjectById.get(row.subjectId);
                          const demands = institution.demands
                            .map((demand, index) => ({ demand, index }))
                            .filter(
                              ({ demand }) =>
                                demand.subjectId === row.subjectId && demand.year === row.year,
                            );
                          const hasDiurno = demands.some(
                            ({ demand }) => demand.shift.trim() === "Diurno",
                          );
                          const suggestedShift = nextShift(row);
                          return (
                            <article
                              key={demandKey(row.subjectId, row.year)}
                              className="grid gap-3 rounded-xl border border-line bg-surface p-3"
                            >
                              <div className="flex flex-wrap items-start justify-between gap-2">
                                <div className="grid gap-0.5">
                                  <strong className="text-sm font-semibold text-ink">
                                    {subject?.name ?? row.subjectId}
                                  </strong>
                                  <span className="text-[11px] text-ink-faint">
                                    {row.subjectId}
                                    {subject
                                      ? ` · ${subject.weeklyPeriods} períodos · ${spaceKindLabel(subject.requiredKind)}`
                                      : ""}
                                    {row.programs.length > 0
                                      ? ` · ${row.programs.join(", ")}`
                                      : ""}
                                  </span>
                                </div>
                                <Button
                                  variant="ghost"
                                  size="xs"
                                  disabled={!suggestedShift}
                                  title={
                                    suggestedShift
                                      ? "Agregar otro turno"
                                      : "Ya se cargaron Diurno, Sabatino y Nocturno"
                                  }
                                  onClick={() => {
                                    if (!suggestedShift) return;
                                    addDemand(
                                      row.subjectId,
                                      row.year,
                                      suggestedShift,
                                      Math.max(1, institution.maxGroupSize),
                                    );
                                  }}
                                >
                                  <Plus className="size-3" aria-hidden="true" />
                                  Turno
                                </Button>
                              </div>

                              {demands.length === 0 ? (
                                <div className="flex flex-wrap items-center gap-2 text-xs text-ink-muted">
                                  <span>Diurno:</span>
                                  <div className="w-24">
                                    <StudentCountInput
                                      value={null}
                                      onCommit={(value) => {
                                        if (value !== null) {
                                          addDemand(row.subjectId, row.year, "Diurno", value);
                                        }
                                      }}
                                      ariaLabel={`Estudiantes de ${subject?.name ?? row.subjectId} en turno Diurno`}
                                    />
                                  </div>
                                  <span className="text-[11px] text-ink-faint">
                                    escribí la cantidad de estudiantes para cargar la demanda
                                  </span>
                                </div>
                              ) : !hasDiurno ? (
                                <div className="flex flex-wrap items-center gap-2 text-xs text-ink-muted">
                                  <span>Diurno:</span>
                                  <div className="w-24">
                                    <StudentCountInput
                                      value={null}
                                      onCommit={(value) => {
                                        if (value !== null) {
                                          addDemand(row.subjectId, row.year, "Diurno", value);
                                        }
                                      }}
                                      ariaLabel={`Estudiantes de ${subject?.name ?? row.subjectId} en turno Diurno`}
                                    />
                                  </div>
                                </div>
                              ) : null}

                              {demands.length > 0 ? (
                                <div className="grid gap-2">
                                  {demands.map(({ demand, index }) => (
                                    <div
                                      key={`${demand.subjectId}:${demand.year}:${demand.shift}:${index}`}
                                      className="flex flex-wrap items-center gap-2 rounded-lg border border-line bg-surface-soft px-2.5 py-2"
                                    >
                                      <div className="w-28">
                                        <CommitInput
                                          className={compactInputClass}
                                          value={demand.shift}
                                          onCommit={(value) =>
                                            updateDemand(index, { shift: value })
                                          }
                                          ariaLabel="Turno"
                                          placeholder="Turno"
                                        />
                                      </div>
                                      <div className="w-24">
                                        <StudentCountInput
                                          value={demand.students}
                                          onCommit={(value) => {
                                            if (value === null) {
                                              removeDemand(index);
                                            } else {
                                              updateDemand(index, { students: value });
                                            }
                                          }}
                                          ariaLabel={`Estudiantes de ${subject?.name ?? row.subjectId} en turno ${demand.shift}`}
                                        />
                                      </div>
                                      <span className="text-[11px] text-ink-faint">
                                        estudiantes
                                      </span>
                                      <div className="ml-auto">
                                        <ConfirmButton
                                          variant="ghostDanger"
                                          size="iconSm"
                                          aria-label="Quitar demanda"
                                          onConfirm={() => removeDemand(index)}
                                          confirmTitle="Quitar demanda"
                                          confirmMessage={`Se quitará la demanda de ${subject?.name ?? row.subjectId} (${row.year}º año, ${demand.shift}).`}
                                          confirmLabel="Quitar"
                                        >
                                          <Trash2 className="size-3.5" aria-hidden="true" />
                                        </ConfirmButton>
                                      </div>
                                    </div>
                                  ))}
                                </div>
                              ) : null}
                            </article>
                          );
                        })}
                      </div>
                    </section>
                  );
                })}
              </div>
            )}

            {extraDemands.length > 0 ? (
              <section className="grid gap-2 rounded-xl border border-warning-line bg-warning-bg/50 p-3">
                <h4 className="text-sm font-semibold text-warning">
                  Demanda fuera de la malla de este cuatrimestre
                </h4>
                <p className="text-xs text-ink-muted">
                  Estas demandas existen pero su materia o año no corresponde al cuatrimestre
                  seleccionado. Podés quitarlas o cambiar el cuatrimestre de la oferta.
                </p>
                <div className="grid gap-1.5">
                  {extraDemands.map(({ demand, index }) => (
                    <div
                      key={`${demand.subjectId}:${demand.year}:${demand.shift}:${index}`}
                      className="flex flex-wrap items-center justify-between gap-2 rounded-lg border border-line bg-surface px-3 py-2 text-xs"
                    >
                      <span>
                        <strong className="text-ink">
                          {subjectById.get(demand.subjectId)?.name ?? demand.subjectId}
                        </strong>{" "}
                        · {demand.year}º año · {demand.shift} · {demand.students} estudiantes
                      </span>
                      <ConfirmButton
                        variant="ghostDanger"
                        size="xs"
                        onConfirm={() => removeDemand(index)}
                        confirmTitle="Quitar demanda"
                        confirmMessage={`Se quitará la demanda de ${demand.subjectId} (${demand.year}º año, ${demand.shift}).`}
                        confirmLabel="Quitar"
                      >
                        Quitar
                      </ConfirmButton>
                    </div>
                  ))}
                </div>
              </section>
            ) : null}
          </>
        ) : null}

        <div className="flex flex-wrap items-center justify-between gap-3 border-t border-line pt-4">
          <p className="text-xs text-ink-faint">
            {activeDemands.length === 0
              ? "Cargá al menos un número de estudiantes para continuar."
              : `${activeDemands.length} demanda${activeDemands.length === 1 ? "" : "s"} cargada${activeDemands.length === 1 ? "" : "s"} en este cuatrimestre`}
          </p>
          <Button
            variant="primary"
            size="md"
            disabled={activeDemands.length === 0}
            onClick={onNext}
          >
            Continuar a grupos
            <ArrowRight className="size-4" aria-hidden="true" />
          </Button>
        </div>
      </section>
    </div>
  );
}
