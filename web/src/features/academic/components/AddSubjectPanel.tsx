import { useState, type FormEvent } from "react";
import { Plus, Search, X } from "lucide-react";
import { Button } from "../../../ui/Button";
import { cx } from "../../../ui/cx";
import { Field, fieldGridClass, inputClass, selectClass } from "../../../ui/Field";
import { NumberInput } from "../../../ui/NumberInput";
import { SPACE_KINDS, type SpaceKind } from "../../../workspace/spaceKinds";
import type {
  CurriculumEntryDto,
  InstitutionDto,
  ProgramDto,
  SubjectDto,
} from "../../../workspace/types";
import { areaColor, termTitle } from "../curriculum";
import { AreaPicker } from "./AreaPicker";

interface AddSubjectPanelProps {
  institution: InstitutionDto;
  program: ProgramDto;
  level: number;
  entries: CurriculumEntryDto[];
  onCancel: () => void;
  onAddExisting: (subjectId: string) => void;
  onCreateSubject: (subject: SubjectDto) => void;
  onCreateArea: (name: string) => { error: string | null; areaId?: string };
}

export function AddSubjectPanel({
  institution,
  program,
  level,
  entries,
  onCancel,
  onAddExisting,
  onCreateSubject,
  onCreateArea,
}: AddSubjectPanelProps) {
  const [query, setQuery] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [createOpen, setCreateOpen] = useState(institution.subjects.length === 0);
  const [draft, setDraft] = useState({
    code: "",
    name: "",
    areaId: institution.areas[0]?.id ?? "",
    weeklyPeriods: 4,
    requiredKind: "aula" as SpaceKind,
  });

  const inPlan = new Set(entries.map((entry) => entry.subjectId));
  const normalizedQuery = query.trim().toLowerCase();
  const available = institution.subjects
    .filter((subject) => !inPlan.has(subject.id))
    .filter((subject) => {
      if (!normalizedQuery) return true;
      return `${subject.id} ${subject.name}`.toLowerCase().includes(normalizedQuery);
    })
    .sort((left, right) => left.name.localeCompare(right.name, "es"));

  const submitNew = (event: FormEvent) => {
    event.preventDefault();
    const code = draft.code.trim();
    const name = draft.name.trim();
    if (!code) return setError("El código de materia es obligatorio.");
    if (/\s/.test(code)) return setError("El código de materia no puede contener espacios.");
    if (institution.subjects.some((subject) => subject.id === code)) {
      return setError(`Ya existe una materia con el código «${code}».`);
    }
    if (!name) return setError("El nombre de la materia es obligatorio.");
    if (!institution.areas.some((area) => area.id === draft.areaId)) {
      return setError("Elegí o creá un área para la materia.");
    }
    if (draft.weeklyPeriods < 1) {
      return setError("Los períodos semanales deben ser mayores que cero.");
    }
    setError(null);
    onCreateSubject({
      id: code,
      name,
      areaId: draft.areaId,
      weeklyPeriods: draft.weeklyPeriods,
      requiredKind: draft.requiredKind,
    });
  };

  return (
    <section className="grid gap-4 rounded-xl border border-line bg-surface p-4 shadow-card">
      <div className="flex items-start justify-between gap-2">
        <div className="grid gap-0.5">
          <span className="text-[10px] font-semibold uppercase tracking-[0.12em] text-brand-600">
            Agregar a {termTitle(program.termLabel, level)}
          </span>
          <h3 className="text-sm font-semibold text-ink">Agregar materia</h3>
          <p className="text-[11px] leading-relaxed text-ink-muted">
            Elegí una materia del catálogo o creá una nueva para este plan.
          </p>
        </div>
        <Button variant="ghost" size="iconSm" onClick={onCancel} aria-label="Cerrar">
          <X className="size-3.5" aria-hidden="true" />
        </Button>
      </div>

      <div className="grid gap-2">
        <div className="relative">
          <Search
            className="pointer-events-none absolute left-2.5 top-1/2 size-3.5 -translate-y-1/2 text-ink-faint"
            aria-hidden="true"
          />
          <input
            className={cx(inputClass, "h-8 pl-8 text-xs")}
            type="search"
            placeholder="Buscar materia existente…"
            value={query}
            onChange={(event) => setQuery(event.target.value)}
          />
        </div>
        {available.length === 0 ? (
          <p className="rounded-lg border border-dashed border-line bg-surface-soft px-2.5 py-2 text-[11px] text-ink-faint">
            {institution.subjects.length === inPlan.size
              ? "Todas las materias del catálogo ya están en este plan."
              : "Sin resultados para la búsqueda."}
          </p>
        ) : (
          <div className="grid max-h-52 gap-1 overflow-y-auto pr-1">
            {available.map((subject) => (
              <button
                key={subject.id}
                type="button"
                className="flex w-full cursor-pointer items-center gap-2 rounded-lg border border-transparent px-2 py-1.5 text-left text-xs text-ink-muted transition-colors hover:border-line hover:bg-surface-soft"
                onClick={() => onAddExisting(subject.id)}
              >
                <span
                  className="size-2 shrink-0 rounded-full"
                  style={{ backgroundColor: areaColor(subject.areaId, institution.areas) }}
                />
                <span className="grid min-w-0 gap-0">
                  <strong className="truncate text-xs font-semibold text-ink">
                    {subject.name}
                  </strong>
                  <span className="truncate text-[10px] text-ink-faint">
                    {subject.id} · {subject.weeklyPeriods} períodos
                  </span>
                </span>
                <Plus className="ml-auto size-3.5 shrink-0 text-ink-faint" aria-hidden="true" />
              </button>
            ))}
          </div>
        )}
      </div>

      <details
        className="rounded-lg border border-line bg-surface-soft p-2.5"
        open={createOpen}
        onToggle={(event) => setCreateOpen(event.currentTarget.open)}
      >
        <summary className="cursor-pointer text-xs font-semibold text-ink-muted">
          Crear materia nueva
        </summary>
        <form className="mt-3 grid gap-3" onSubmit={submitNew}>
          <div className={fieldGridClass}>
            <Field label="Código">
              <input
                className={inputClass}
                placeholder="ej. mate-1"
                value={draft.code}
                onChange={(event) =>
                  setDraft((current) => ({ ...current, code: event.target.value }))
                }
              />
            </Field>
            <Field label="Nombre">
              <input
                className={inputClass}
                placeholder="ej. Matemática I"
                value={draft.name}
                onChange={(event) =>
                  setDraft((current) => ({ ...current, name: event.target.value }))
                }
              />
            </Field>
            <Field label="Área">
              <AreaPicker
                areas={institution.areas}
                value={draft.areaId}
                onSelect={(areaId) => setDraft((current) => ({ ...current, areaId }))}
                onCreate={onCreateArea}
                onCreated={(areaId) => setDraft((current) => ({ ...current, areaId }))}
              />
            </Field>
            <Field label="Períodos semanales">
              <NumberInput
                className={inputClass}
                min={1}
                value={draft.weeklyPeriods}
                onValueChange={(weeklyPeriods) =>
                  setDraft((current) => ({ ...current, weeklyPeriods }))
                }
              />
            </Field>
            <Field label="Tipo de espacio requerido" className="sm:col-span-2">
              <select
                className={selectClass}
                value={draft.requiredKind}
                onChange={(event) =>
                  setDraft((current) => ({
                    ...current,
                    requiredKind: event.target.value as SpaceKind,
                  }))
                }
              >
                {SPACE_KINDS.map((kind) => (
                  <option key={kind.value} value={kind.value}>
                    {kind.label}
                  </option>
                ))}
              </select>
            </Field>
          </div>
          {error ? <p className="text-[11px] text-danger">{error}</p> : null}
          <div className="flex justify-end">
            <Button type="submit" variant="primary" size="sm">
              <Plus className="size-3.5" aria-hidden="true" />
              Crear y agregar
            </Button>
          </div>
        </form>
      </details>
    </section>
  );
}
