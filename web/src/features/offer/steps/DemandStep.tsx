import { useState } from "react";
import { Plus, Trash2 } from "lucide-react";
import { SPACE_KINDS } from "../../../workspace/spaceKinds";
import type { AreaDto, SpaceKind } from "../../../workspace/types";
import { useWorkspace } from "../../../workspace/WorkspaceContext";
import { Button } from "../../../ui/Button";
import { ConfirmButton } from "../../../ui/ConfirmButton";
import { NumberInput } from "../../../ui/NumberInput";
import {
  Field,
  compactInputClass,
  compactSelectClass,
  inputClass,
  selectClass,
} from "../../../ui/Field";
import { panelClass } from "../../../ui/Panel";
import { cx } from "../../../ui/cx";
import { DatasetImportCard } from "../components/DatasetImportCard";
import { CommitInput } from "../components/CommitInput";

interface OfferStepProps {
  onNext: () => void;
}

function slugify(value: string): string {
  const base = value
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "")
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-+|-+$/g, "");
  return base || "area";
}

function resolveArea(
  areas: AreaDto[],
  raw: string,
): { areas: AreaDto[]; areaId: string } {
  const value = raw.trim();
  const normalized = value.toLowerCase();
  const existing = areas.find(
    (area) => area.id.toLowerCase() === normalized || area.name.toLowerCase() === normalized,
  );
  if (existing) return { areas, areaId: existing.id };

  const base = slugify(value);
  let id = base;
  let suffix = 2;
  while (areas.some((area) => area.id === id)) {
    id = `${base}-${suffix}`;
    suffix += 1;
  }
  return {
    areas: [...areas, { id, name: value }],
    areaId: id,
  };
}

export function DemandStep({ onNext }: OfferStepProps) {
  const { workspace, updateInstitution } = useWorkspace();
  const [error, setError] = useState<string | null>(null);
  const [showImport, setShowImport] = useState(
    () => (workspace?.parameters.institution.demands.length ?? 0) === 0,
  );
  const [adding, setAdding] = useState(false);
  const [draft, setDraft] = useState({
    code: "",
    name: "",
    area: "",
    weeklyPeriods: 4,
    requiredKind: "aula" as SpaceKind,
    shift: "Diurno",
    students: 30,
  });

  if (!workspace) return null;
  const { institution } = workspace.parameters;

  const subjectById = new Map(institution.subjects.map((subject) => [subject.id, subject]));

  const updateDemand = (
    index: number,
    patch: Partial<{ shift: string; students: number }>,
  ): boolean => {
    const next = institution.demands.map((demand, current) =>
      current === index ? { ...demand, ...patch } : demand,
    );
    const updated = { ...next[index], shift: next[index].shift.trim() };
    next[index] = updated;

    if (!updated.shift) {
      setError("El turno no puede estar vacío.");
      return false;
    }
    if (updated.students < 1) {
      setError("Los estudiantes deben ser mayores que cero.");
      return false;
    }
    if (
      next.some(
        (demand, current) =>
          current !== index &&
          demand.subjectId === updated.subjectId &&
          demand.shift === updated.shift,
      )
    ) {
      setError("Ya hay una demanda para esa materia en ese turno.");
      return false;
    }

    setError(null);
    updateInstitution({ ...institution, demands: next });
    return true;
  };

  const updateSubject = (
    subjectId: string,
    patch: Partial<{ name: string; areaId: string; weeklyPeriods: number; requiredKind: SpaceKind }>,
  ): boolean => {
    const current = subjectById.get(subjectId);
    if (!current) return false;
    const next = { ...current, ...patch };

    if (!next.name.trim()) {
      setError("El nombre de la materia no puede estar vacío.");
      return false;
    }
    if (!institution.areas.some((area) => area.id === next.areaId)) {
      setError("Elegí un área válida para la materia.");
      return false;
    }
    if (next.weeklyPeriods < 1) {
      setError("Los períodos semanales deben ser mayores que cero.");
      return false;
    }

    setError(null);
    updateInstitution({
      ...institution,
      subjects: institution.subjects.map((subject) =>
        subject.id === subjectId ? { ...next, name: next.name.trim() } : subject,
      ),
    });
    return true;
  };

  const removeDemand = (index: number) => {
    const demand = institution.demands[index];
    const demands = institution.demands.filter((_, current) => current !== index);
    const subjectStillUsed =
      demands.some((item) => item.subjectId === demand.subjectId) ||
      institution.groups.some((group) => group.subjectId === demand.subjectId);
    const subjects = subjectStillUsed
      ? institution.subjects
      : institution.subjects.filter((subject) => subject.id !== demand.subjectId);
    setError(null);
    updateInstitution({ ...institution, demands, subjects });
  };

  const submitNew = () => {
    const code = draft.code.trim();
    const name = draft.name.trim();
    const areaRaw = draft.area.trim();
    const shift = draft.shift.trim();

    if (!code) {
      setError("El código de materia es obligatorio.");
      return;
    }
    if (/\s/.test(code)) {
      setError("El código de materia no puede contener espacios.");
      return;
    }
    if (subjectById.has(code)) {
      setError(`Ya existe una materia con el código «${code}».`);
      return;
    }
    if (!name) {
      setError("El nombre de la materia es obligatorio.");
      return;
    }
    if (!areaRaw) {
      setError("El área es obligatoria.");
      return;
    }
    if (draft.weeklyPeriods < 1) {
      setError("Los períodos semanales deben ser mayores que cero.");
      return;
    }
    if (!shift) {
      setError("El turno es obligatorio.");
      return;
    }
    if (draft.students < 1) {
      setError("Los estudiantes deben ser mayores que cero.");
      return;
    }

    const resolved = resolveArea(institution.areas, areaRaw);
    setError(null);
    updateInstitution({
      ...institution,
      areas: resolved.areas,
      subjects: [
        ...institution.subjects,
        {
          id: code,
          name,
          areaId: resolved.areaId,
          weeklyPeriods: draft.weeklyPeriods,
          requiredKind: draft.requiredKind,
        },
      ],
      demands: [...institution.demands, { subjectId: code, shift, students: draft.students }],
    });
    setDraft({
      code: "",
      name: "",
      area: "",
      weeklyPeriods: 4,
      requiredKind: "aula",
      shift: "Diurno",
      students: Math.max(1, institution.maxGroupSize),
    });
    setAdding(false);
  };

  return (
    <div className="grid gap-5">
      <section className={cx(panelClass, "grid min-w-0 gap-5 p-5 sm:p-6")}>
        <div className="grid gap-1">
          <h3 className="text-base font-semibold tracking-tight text-ink">Materias y demanda</h3>
          <p className="text-xs leading-relaxed text-ink-muted">
            Cargá qué materias se van a ofertar y cuántos estudiantes se esperan en cada turno.
            La universidad ya resuelve prerrequisitos e inscripción.
          </p>
        </div>
        <div className="flex flex-wrap items-start justify-between gap-3">
          <div className="grid gap-1">
            <h3 className="text-base font-semibold tracking-tight text-ink">
              Materias a ofertar
            </h3>
            <p className="text-xs leading-relaxed text-ink-muted">
              {institution.demands.length} demanda{institution.demands.length === 1 ? "" : "s"} ·{" "}
              {institution.subjects.length} materia{institution.subjects.length === 1 ? "" : "s"}
            </p>
          </div>
          <div className="flex flex-wrap gap-2">
            <Button
              variant="primary"
              size="sm"
              onClick={() => setShowImport((value) => !value)}
            >
              {showImport ? "Ocultar importación" : "Importar planilla"}
            </Button>
            <Button
              variant="soft"
              size="sm"
              disabled={adding}
              onClick={() => setAdding(true)}
            >
              <Plus className="size-3.5" aria-hidden="true" />
              Agregar materia
            </Button>
          </div>
        </div>

        {showImport ? (
          <DatasetImportCard datasetId="planning" />
        ) : null}

        {error ? (
          <p
            className="rounded-lg border border-danger-line bg-danger-bg px-3 py-2 text-xs text-danger"
            role="alert"
          >
            {error}
          </p>
        ) : null}

        {adding ? (
          <section className="grid gap-3 rounded-xl border border-brand-200 bg-brand-50/50 p-4">
            <h4 className="text-sm font-semibold text-ink">Nueva materia y demanda</h4>
            <div className="grid gap-3 md:grid-cols-4">
              <Field label="Código">
                <input
                  className={inputClass}
                  placeholder="mate-1"
                  value={draft.code}
                  onChange={(event) => setDraft({ ...draft, code: event.target.value })}
                />
              </Field>
              <Field label="Nombre">
                <input
                  className={inputClass}
                  placeholder="Matemática I"
                  value={draft.name}
                  onChange={(event) => setDraft({ ...draft, name: event.target.value })}
                />
              </Field>
              <Field label="Área">
                <input
                  className={inputClass}
                  list="offer-areas"
                  placeholder="Matemática"
                  value={draft.area}
                  onChange={(event) => setDraft({ ...draft, area: event.target.value })}
                />
                <datalist id="offer-areas">
                  {institution.areas.map((area) => (
                    <option key={area.id} value={area.name} />
                  ))}
                </datalist>
              </Field>
              <Field label="Tipo de espacio">
                <select
                  className={selectClass}
                  value={draft.requiredKind}
                  onChange={(event) =>
                    setDraft({ ...draft, requiredKind: event.target.value as SpaceKind })
                  }
                >
                  {SPACE_KINDS.map((kind) => (
                    <option key={kind.value} value={kind.value}>
                      {kind.label}
                    </option>
                  ))}
                </select>
              </Field>
              <Field label="Períodos semanales">
                <NumberInput
                  className={inputClass}
                  min={1}
                  value={draft.weeklyPeriods}
                  onValueChange={(weeklyPeriods) => setDraft({ ...draft, weeklyPeriods })}
                />
              </Field>
              <Field label="Turno">
                <input
                  className={inputClass}
                  placeholder="Diurno"
                  value={draft.shift}
                  onChange={(event) => setDraft({ ...draft, shift: event.target.value })}
                />
              </Field>
              <Field label="Estudiantes">
                <NumberInput
                  className={inputClass}
                  min={1}
                  value={draft.students}
                  onValueChange={(students) => setDraft({ ...draft, students })}
                />
              </Field>
            </div>
            <div className="flex flex-wrap justify-end gap-2">
              <Button variant="ghost" size="sm" onClick={() => setAdding(false)}>
                Cancelar
              </Button>
              <Button variant="primary" size="sm" onClick={submitNew}>
                Agregar a la oferta
              </Button>
            </div>
          </section>
        ) : null}

        {institution.demands.length === 0 ? (
          <div className="rounded-xl border border-dashed border-line bg-surface-soft px-4 py-8 text-center">
            <p className="text-sm font-medium text-ink">Todavía no cargaste materias ni demanda.</p>
            <p className="mt-1 text-xs text-ink-muted">
              Descargá la plantilla, completala y subila, o agregá una materia a mano.
            </p>
          </div>
        ) : (
          <div className="overflow-x-auto rounded-xl border border-line">
            <table className="w-full min-w-[1080px] border-collapse text-left text-xs">
              <thead className="bg-surface-soft text-[10px] uppercase tracking-[0.08em] text-ink-faint">
                <tr>
                  <th className="px-2.5 py-2 font-semibold">Código</th>
                  <th className="px-2.5 py-2 font-semibold">Materia</th>
                  <th className="px-2.5 py-2 font-semibold">Área</th>
                  <th className="px-2.5 py-2 font-semibold">Períodos</th>
                  <th className="px-2.5 py-2 font-semibold">Tipo de espacio</th>
                  <th className="px-2.5 py-2 font-semibold">Turno</th>
                  <th className="px-2.5 py-2 font-semibold">Estudiantes</th>
                  <th className="w-10 px-2.5 py-2" aria-label="Acciones" />
                </tr>
              </thead>
              <tbody>
                {institution.demands.map((demand, index) => {
                  const subject = subjectById.get(demand.subjectId);
                  if (!subject) return null;
                  return (
                    <tr key={`${demand.subjectId}:${demand.shift}:${index}`} className="border-t border-line">
                      <td className="px-2.5 py-2 align-middle">
                        <code className="rounded bg-surface-soft px-1.5 py-0.5 text-[11px] text-ink-muted">
                          {subject.id}
                        </code>
                      </td>
                      <td className="px-2.5 py-2 align-middle">
                        <CommitInput
                          className={compactInputClass}
                          value={subject.name}
                          onCommit={(value) => updateSubject(subject.id, { name: value })}
                          ariaLabel="Nombre de la materia"
                        />
                      </td>
                      <td className="px-2.5 py-2 align-middle">
                        <select
                          className={compactSelectClass}
                          value={subject.areaId}
                          onChange={(event) =>
                            updateSubject(subject.id, { areaId: event.target.value })
                          }
                          aria-label="Área"
                        >
                          {institution.areas.map((area) => (
                            <option key={area.id} value={area.id}>
                              {area.name}
                            </option>
                          ))}
                        </select>
                      </td>
                      <td className="w-[86px] px-2.5 py-2 align-middle">
                        <NumberInput
                          className={compactInputClass}
                          min={1}
                          value={subject.weeklyPeriods}
                          onValueChange={(weeklyPeriods) =>
                            updateSubject(subject.id, { weeklyPeriods })
                          }
                        />
                      </td>
                      <td className="px-2.5 py-2 align-middle">
                        <select
                          className={compactSelectClass}
                          value={subject.requiredKind}
                          onChange={(event) =>
                            updateSubject(subject.id, {
                              requiredKind: event.target.value as SpaceKind,
                            })
                          }
                          aria-label="Tipo de espacio"
                        >
                          {SPACE_KINDS.map((kind) => (
                            <option key={kind.value} value={kind.value}>
                              {kind.label}
                            </option>
                          ))}
                        </select>
                      </td>
                      <td className="w-28 px-2.5 py-2 align-middle">
                        <CommitInput
                          className={compactInputClass}
                          value={demand.shift}
                          onCommit={(value) => updateDemand(index, { shift: value })}
                          ariaLabel="Turno"
                          placeholder="Diurno"
                        />
                      </td>
                      <td className="w-[94px] px-2.5 py-2 align-middle">
                        <NumberInput
                          className={compactInputClass}
                          min={1}
                          value={demand.students}
                          onValueChange={(students) => updateDemand(index, { students })}
                        />
                      </td>
                      <td className="px-2.5 py-2 text-right align-middle">
                        <ConfirmButton
                          variant="ghostDanger"
                          size="iconSm"
                          aria-label="Quitar demanda"
                          onConfirm={() => removeDemand(index)}
                          confirmTitle="Quitar de la oferta"
                          confirmMessage={`Se quitará la demanda de ${subject.name} en turno ${demand.shift}.`}
                          confirmLabel="Quitar"
                        >
                          <Trash2 className="size-3.5" aria-hidden="true" />
                        </ConfirmButton>
                      </td>
                    </tr>
                  );
                })}
              </tbody>
            </table>
          </div>
        )}

        <div className="flex flex-wrap items-center justify-between gap-3 border-t border-line pt-4">
          <p className="text-xs text-ink-faint">
            {institution.demands.length === 0
              ? "Cargá al menos una materia con estudiantes para continuar."
              : "Podés ajustar más adelante desde Configuración."}
          </p>
          <Button
            variant="primary"
            size="md"
            disabled={institution.demands.length === 0}
            onClick={onNext}
          >
            Continuar con docentes y espacios
          </Button>
        </div>
      </section>
    </div>
  );
}
