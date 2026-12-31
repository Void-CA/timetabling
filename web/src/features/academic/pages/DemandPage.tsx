import { useState } from "react";
import { Plus, Trash2 } from "lucide-react";
import { navigate } from "../../../app/routes";
import { subjectName } from "../../../workspace/format";
import type { DemandDto } from "../../../workspace/types";
import { useWorkspace } from "../../../workspace/WorkspaceContext";
import { Button } from "../../../ui/Button";
import { ConfirmButton } from "../../../ui/ConfirmButton";
import { NumberInput } from "../../../ui/NumberInput";
import { Field, inputClass, selectClass } from "../../../ui/Field";
import { SectionHeading } from "../../../ui/SectionHeading";
import { PageHeading } from "../../../ui/PageHeading";
import { panelClass } from "../../../ui/Panel";
import { cx } from "../../../ui/cx";

function demandKey(demand: DemandDto): string {
  return `${demand.subjectId}::${demand.shift}`;
}

export function DemandPage() {
  const { workspace, updateInstitution } = useWorkspace();
  const [formError, setFormError] = useState<string | null>(null);
  if (!workspace) return null;
  const { institution } = workspace.parameters;
  const maxGroupSize = Math.max(1, institution.maxGroupSize);

  const setDemands = (demands: DemandDto[]) => updateInstitution({ ...institution, demands });

  const updateDemand = (index: number, patch: Partial<DemandDto>) => {
    const next = institution.demands.map((demand, current) =>
      current === index ? { ...demand, ...patch } : demand,
    );
    const updated = next[index];

    if (!updated.shift.trim()) {
      setFormError("El turno no puede estar vacío.");
      return;
    }
    if (updated.students < 1) {
      setFormError("Los estudiantes deben ser mayores que cero.");
      return;
    }
    const duplicate = next.some(
      (demand, current) =>
        current !== index &&
        demand.subjectId === updated.subjectId &&
        demand.shift.trim() === updated.shift.trim(),
    );
    if (duplicate) {
      setFormError("Ya existe una demanda para esa materia y turno.");
      return;
    }

    setFormError(null);
    setDemands(next);
  };

  const addDemand = () => {
    const subject = institution.subjects[0];
    if (!subject) return;
    const usedShifts = new Set(
      institution.demands
        .filter((demand) => demand.subjectId === subject.id)
        .map((demand) => demand.shift),
    );
    let shift = "Diurno";
    if (usedShifts.has(shift)) shift = usedShifts.has("Sabatino") ? "Nocturno" : "Sabatino";
    setFormError(null);
    setDemands([
      ...institution.demands,
      { subjectId: subject.id, shift, students: maxGroupSize },
    ]);
  };

  return (
    <section className="grid gap-5">
      <PageHeading
        eyebrow="03 · Entrada"
        title="Demanda"
        description="Estudiantes esperados por materia y turno: la entrada para generar la oferta."
      />
      <div className={cx(panelClass, "grid min-w-0 gap-5 p-5 sm:p-6")}>
      {formError ? (
        <p
          className="rounded-lg border border-danger-line bg-danger-bg px-3 py-2 text-xs text-danger"
          role="alert"
        >
          {formError}
        </p>
      ) : null}
      <section className="grid gap-3 rounded-xl border border-line bg-surface-soft p-4">
        <SectionHeading
          title="Demanda esperada"
          meta={`${institution.demands.length} materia${institution.demands.length === 1 ? "" : "s"} con demanda`}
        />
        <p className="text-xs leading-relaxed text-ink-muted">
          Cargá cuántos estudiantes se esperan por materia y turno. La universidad resuelve
          inscripción y prerrequisitos; acá solo se define la entrada para generar la oferta.
        </p>
        <div className="max-w-xs">
          <Field label="Máximo recomendado de estudiantes por grupo">
            <NumberInput
              className={inputClass}
              min={1}
              value={institution.maxGroupSize}
              onValueChange={(value) =>
                updateInstitution({
                  ...institution,
                  maxGroupSize: Math.max(1, value),
                })
              }
            />
          </Field>
        </div>
      </section>

      <section className="grid gap-3">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <h3 className="text-sm font-semibold tracking-tight text-ink">Demanda por materia y turno</h3>
          <div className="flex flex-wrap gap-2">
            <Button
              variant="outline"
              size="sm"
              onClick={() => navigate({ page: "groups" })}
            >
              Ir a Grupos
            </Button>
            <Button
              variant="soft"
              size="sm"
              disabled={institution.subjects.length === 0}
              onClick={addDemand}
            >
              <Plus className="size-3.5" aria-hidden="true" />
              Demanda
            </Button>
          </div>
        </div>

        {institution.subjects.length === 0 ? (
          <p className="rounded-xl border border-line bg-surface-soft px-3 py-4 text-xs text-ink-faint">
            Primero cargá materias en la pestaña Materias.
          </p>
        ) : institution.demands.length === 0 ? (
          <p className="rounded-xl border border-line bg-surface-soft px-3 py-4 text-xs text-ink-faint">
            Todavía no hay demanda cargada.
          </p>
        ) : (
          <div className="grid gap-2">
            {institution.demands.map((demand, index) => {
              const groupCount = Math.max(1, Math.ceil(demand.students / maxGroupSize));
              return (
                <div
                  key={`${demandKey(demand)}::${index}`}
                  className="grid gap-3 rounded-xl border border-line bg-surface p-3 md:grid-cols-[minmax(180px,1.4fr)_minmax(120px,0.8fr)_minmax(120px,0.7fr)_auto] md:items-end"
                >
                  <Field label="Materia">
                    <select
                      className={inputClass}
                      value={demand.subjectId}
                      onChange={(event) => updateDemand(index, { subjectId: event.target.value })}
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
                      value={demand.shift}
                      placeholder="Diurno / Sabatino"
                      onChange={(event) => updateDemand(index, { shift: event.target.value })}
                    />
                  </Field>
                  <Field label="Estudiantes">
                    <NumberInput
                      className={inputClass}
                      min={1}
                      value={demand.students}
                      onValueChange={(students) => updateDemand(index, { students })}
                    />
                  </Field>
                  <div className="flex items-center justify-between gap-3 md:justify-end">
                    <span className="text-[11px] text-ink-faint">
                      {groupCount} grupo{groupCount === 1 ? "" : "s"}
                    </span>
                    <ConfirmButton
                      variant="ghostDanger"
                      size="iconSm"
                      aria-label="Eliminar demanda"
                      onConfirm={() => {
                        setFormError(null);
                        setDemands(institution.demands.filter((_, item) => item !== index));
                      }}
                      confirmTitle="Eliminar demanda"
                      confirmMessage={`Se quitará la demanda de ${subjectName(institution, demand.subjectId)} en turno ${demand.shift}. Los grupos ya generados no se borran automáticamente.`}
                      confirmLabel="Eliminar demanda"
                    >
                      <Trash2 className="size-3.5" aria-hidden="true" />
                    </ConfirmButton>
                  </div>
                </div>
              );
            })}
          </div>
        )}
      </section>
      </div>
    </section>
  );
}
