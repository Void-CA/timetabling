import { useEffect, useState } from "react";
import { AlertTriangle, Trash2 } from "lucide-react";
import { ConfirmButton } from "../../../ui/ConfirmButton";
import {
  Field,
  checkboxChipClass,
  fieldGridClass,
  inputClass,
  selectClass,
} from "../../../ui/Field";
import { NumberInput } from "../../../ui/NumberInput";
import { SectionHeading } from "../../../ui/SectionHeading";
import { SPACE_KINDS } from "../../../workspace/spaceKinds";
import type {
  CurriculumEntryDto,
  InstitutionDto,
  ProgramDto,
  SubjectDto,
} from "../../../workspace/types";
import {
  entryTitle,
  isLatePrerequisite,
  termsForYear,
  wouldCreateCycle,
} from "../curriculum";
import { AreaPicker } from "./AreaPicker";

interface EntryEditorProps {
  institution: InstitutionDto;
  program: ProgramDto;
  entry: CurriculumEntryDto;
  entries: CurriculumEntryDto[];
  onPatchSubject: (subjectId: string, patch: Partial<SubjectDto>) => void;
  onPatchEntry: (
    subjectId: string,
    patch: Partial<Pick<CurriculumEntryDto, "year" | "term" | "prerequisites">>,
  ) => void;
  onRemoveEntry: (subjectId: string) => void;
  onCreateAreaForSubject: (
    subjectId: string,
    name: string,
  ) => { error: string | null; areaId?: string };
}

export function EntryEditor({
  institution,
  program,
  entry,
  entries,
  onPatchSubject,
  onPatchEntry,
  onRemoveEntry,
  onCreateAreaForSubject,
}: EntryEditorProps) {
  const [prerequisiteError, setPrerequisiteError] = useState<string | null>(null);
  const subject = institution.subjects.find((item) => item.id === entry.subjectId);
  const subjectById = new Map(institution.subjects.map((item) => [item.id, item]));

  useEffect(() => {
    setPrerequisiteError(null);
  }, [entry.subjectId]);

  if (!subject) return null;

  const otherEntries = [...entries]
    .filter((item) => item.subjectId !== entry.subjectId)
    .sort((left, right) => {
      if (left.year !== right.year) return left.year - right.year;
      if (left.term !== right.term) return left.term - right.term;
      const leftName = subjectById.get(left.subjectId)?.name ?? left.subjectId;
      const rightName = subjectById.get(right.subjectId)?.name ?? right.subjectId;
      return leftName.localeCompare(rightName, "es");
    });
  const entryBySubject = new Map(entries.map((item) => [item.subjectId, item]));
  const latePrerequisites = entry.prerequisites
    .map((id) => entryBySubject.get(id))
    .filter((item): item is CurriculumEntryDto => Boolean(item && isLatePrerequisite(item, entry)))
    .map((item) => subjectById.get(item.subjectId)?.name ?? item.subjectId);

  const togglePrerequisite = (prerequisiteId: string, checked: boolean) => {
    if (checked) {
      if (wouldCreateCycle(entries, entry.subjectId, prerequisiteId)) {
        const prerequisiteName = subjectById.get(prerequisiteId)?.name ?? prerequisiteId;
        setPrerequisiteError(
          `Agregar «${prerequisiteName}» como prerrequisito crea un ciclo de prerrequisitos.`,
        );
        return;
      }
      setPrerequisiteError(null);
      onPatchEntry(entry.subjectId, {
        prerequisites: [...entry.prerequisites, prerequisiteId],
      });
    } else {
      setPrerequisiteError(null);
      onPatchEntry(entry.subjectId, {
        prerequisites: entry.prerequisites.filter((id) => id !== prerequisiteId),
      });
    }
  };

  return (
    <section className="grid gap-4 rounded-xl border border-line bg-surface p-4 shadow-card">
      <div className="flex items-start justify-between gap-3">
        <div className="grid gap-0.5">
          <span className="text-[10px] font-semibold uppercase tracking-[0.12em] text-brand-600">
            Materia del plan
          </span>
          <h3 className="text-sm font-semibold leading-tight text-ink">
            {subject.name || subject.id}
          </h3>
          <span className="text-[11px] text-ink-faint">Código {entry.subjectId}</span>
        </div>
        <ConfirmButton
          variant="ghostDanger"
          size="iconSm"
          onConfirm={() => onRemoveEntry(entry.subjectId)}
          confirmTitle="Quitar materia del plan"
          confirmMessage={`Se quitará «${subject.name}» del plan de ${program.name}. La materia y sus datos de catálogo se conservan, y se limpian las referencias como prerrequisito en este plan.`}
          confirmLabel="Quitar del plan"
          aria-label="Quitar materia del plan"
        >
          <Trash2 className="size-3.5" aria-hidden="true" />
        </ConfirmButton>
      </div>

      <div className={fieldGridClass}>
        <Field label="Nombre">
          <input
            className={inputClass}
            value={subject.name}
            onChange={(event) => onPatchSubject(entry.subjectId, { name: event.target.value })}
          />
        </Field>
        <Field label="Área">
          <AreaPicker
            areas={institution.areas}
            value={subject.areaId}
            onSelect={(areaId) => onPatchSubject(entry.subjectId, { areaId })}
            onCreate={(name) => onCreateAreaForSubject(entry.subjectId, name)}
          />
        </Field>
        <Field label="Períodos semanales">
          <NumberInput
            className={inputClass}
            min={1}
            value={subject.weeklyPeriods}
            onValueChange={(weeklyPeriods) =>
              onPatchSubject(entry.subjectId, { weeklyPeriods })
            }
          />
        </Field>
        <Field label="Tipo de espacio requerido">
          <select
            className={selectClass}
            value={subject.requiredKind}
            onChange={(event) =>
              onPatchSubject(entry.subjectId, {
                requiredKind: event.target.value as SubjectDto["requiredKind"],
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
        <Field label="Año">
          <select
            className={selectClass}
            value={entry.year}
            onChange={(event) => {
              const year = Number(event.target.value);
              const term = year === 5 ? 1 : Math.min(entry.term, 3);
              onPatchEntry(entry.subjectId, { year, term });
            }}
          >
            {[1, 2, 3, 4, 5].map((year) => (
              <option key={year} value={year}>
                {year}º año
              </option>
            ))}
          </select>
        </Field>
        <Field label="Cuatrimestre">
          <select
            className={selectClass}
            value={entry.term}
            onChange={(event) =>
              onPatchEntry(entry.subjectId, { term: Number(event.target.value) })
            }
          >
            {termsForYear(entry.year).map((term) => (
              <option key={term} value={term}>
                Cuatrimestre {term}
              </option>
            ))}
          </select>
        </Field>
      </div>

      <p className="text-[11px] leading-relaxed text-ink-faint">
        Nombre, área, carga y tipo de espacio son del catálogo global de materias y se comparten
        entre carreras.
      </p>

      <div className="grid gap-2 border-t border-line pt-3">
        <SectionHeading
          title="Prerrequisitos"
          meta={entry.prerequisites.length > 0 ? `${entry.prerequisites.length}` : "ninguno"}
          level="subsection"
        />
        {otherEntries.length === 0 ? (
          <p className="text-xs text-ink-faint">
            Agregá más materias al plan para definir prerrequisitos.
          </p>
        ) : (
          <div className="flex flex-wrap gap-1.5">
            {otherEntries.map((other) => {
              const otherSubject = subjectById.get(other.subjectId);
              const checked = entry.prerequisites.includes(other.subjectId);
              return (
                <label key={other.subjectId} className={checkboxChipClass}>
                  <input
                    type="checkbox"
                    className="size-3"
                    checked={checked}
                    onChange={(event) =>
                      togglePrerequisite(other.subjectId, event.target.checked)
                    }
                  />
                  <span>
                    {otherSubject?.name ?? other.subjectId}
                    <span className="ml-1 text-[10px] text-ink-faint">
                      ({entryTitle(other.year, other.term)})
                    </span>
                  </span>
                </label>
              );
            })}
          </div>
        )}
        {prerequisiteError ? (
          <p className="flex items-start gap-1.5 rounded-lg border border-danger-line bg-danger-bg px-2.5 py-2 text-[11px] leading-relaxed text-danger">
            <AlertTriangle className="mt-0.5 size-3.5 shrink-0" aria-hidden="true" />
            {prerequisiteError}
          </p>
        ) : null}
        {latePrerequisites.length > 0 ? (
          <p className="flex items-start gap-1.5 rounded-lg border border-warning-line bg-warning-bg px-2.5 py-2 text-[11px] leading-relaxed text-warning">
            <AlertTriangle className="mt-0.5 size-3.5 shrink-0" aria-hidden="true" />
            <span>
              Prerrequisito en el mismo cuatrimestre o posterior: {latePrerequisites.join(", ")}. Se
              permite guardar, pero conviene revisarlo.
            </span>
          </p>
        ) : null}
        <p className="text-[11px] leading-relaxed text-ink-faint">
          Marcá materias del mismo plan que deben aprobarse antes de cursar esta. No se permiten
          ciclos.
        </p>
      </div>
    </section>
  );
}
