import { AlertTriangle, Plus } from "lucide-react";
import { Button } from "../../../ui/Button";
import { cx } from "../../../ui/cx";
import type {
  CurriculumEntryDto,
  InstitutionDto,
  ProgramDto,
} from "../../../workspace/types";
import { areaColor, termTitle } from "../curriculum";

interface TermsBoardProps {
  institution: InstitutionDto;
  program: ProgramDto;
  entries: CurriculumEntryDto[];
  selectedSubjectId: string | null;
  onSelect: (subjectId: string) => void;
  onAdd: (level: number) => void;
}

export function TermsBoard({
  institution,
  program,
  entries,
  selectedSubjectId,
  onSelect,
  onAdd,
}: TermsBoardProps) {
  const subjectById = new Map(institution.subjects.map((subject) => [subject.id, subject]));
  const entryBySubject = new Map(entries.map((entry) => [entry.subjectId, entry]));
  const terms = Array.from({ length: program.termCount }, (_, index) => index + 1);

  return (
    <div className="min-w-0 overflow-x-auto pb-2">
      <div className="flex min-w-max items-start gap-3">
        {terms.map((level) => {
          const termEntries = entries
            .filter((entry) => entry.level === level)
            .sort((left, right) => {
              const leftName = subjectById.get(left.subjectId)?.name ?? left.subjectId;
              const rightName = subjectById.get(right.subjectId)?.name ?? right.subjectId;
              return leftName.localeCompare(rightName, "es");
            });

          return (
            <section
              key={level}
              className="grid w-64 shrink-0 content-start gap-2 rounded-xl border border-line bg-surface-soft/70 p-2.5"
            >
              <header className="flex items-center justify-between gap-2 px-0.5">
                <div className="grid gap-0">
                  <h4 className="text-xs font-semibold text-ink">
                    {termTitle(program.termLabel, level)}
                  </h4>
                  <span className="text-[10px] text-ink-faint">
                    {termEntries.length} materia{termEntries.length === 1 ? "" : "s"}
                  </span>
                </div>
                <Button
                  variant="ghost"
                  size="iconSm"
                  onClick={() => onAdd(level)}
                  aria-label={`Agregar materia en ${termTitle(program.termLabel, level)}`}
                  title="Agregar materia en este nivel"
                >
                  <Plus className="size-3.5" aria-hidden="true" />
                </Button>
              </header>

              {termEntries.length === 0 ? (
                <button
                  type="button"
                  className="grid min-h-16 cursor-pointer place-items-center rounded-lg border border-dashed border-line bg-surface/60 px-2 text-center text-[11px] text-ink-faint transition-colors hover:border-brand-600 hover:text-brand-800"
                  onClick={() => onAdd(level)}
                >
                  Agregar materia
                </button>
              ) : (
                <div className="grid gap-2">
                  {termEntries.map((entry) => {
                    const subject = subjectById.get(entry.subjectId);
                    const active = selectedSubjectId === entry.subjectId;
                    const prerequisites = entry.prerequisites
                      .map((id) => subjectById.get(id)?.name ?? id)
                      .join(", ");
                    const latePrerequisite = entry.prerequisites.some((id) => {
                      const prerequisite = entryBySubject.get(id);
                      return prerequisite && prerequisite.level >= entry.level;
                    });
                    const area = institution.areas.find((item) => item.id === subject?.areaId);

                    return (
                      <button
                        key={entry.subjectId}
                        type="button"
                        onClick={() => onSelect(entry.subjectId)}
                        className={cx(
                          "grid w-full cursor-pointer gap-1 rounded-lg border bg-surface p-2.5 text-left shadow-card transition-colors",
                          active
                            ? "border-brand-600 ring-2 ring-brand-600/15"
                            : "border-line hover:border-brand-600",
                        )}
                      >
                        <span className="flex items-start gap-2">
                          <span
                            className="mt-1 size-2 shrink-0 rounded-full"
                            style={{ backgroundColor: areaColor(subject?.areaId ?? "", institution.areas) }}
                            title={area?.name ?? "Sin área"}
                          />
                          <span className="grid min-w-0 gap-0.5">
                            <strong className="truncate text-[13px] font-semibold leading-tight text-ink">
                              {subject?.name ?? entry.subjectId}
                            </strong>
                            <span className="truncate text-[11px] text-ink-faint">
                              {entry.subjectId}
                              {subject ? ` · ${subject.weeklyPeriods} períodos` : ""}
                            </span>
                          </span>
                        </span>
                        {prerequisites ? (
                          <span
                            className={cx(
                              "flex items-start gap-1 text-[10px] leading-snug",
                              latePrerequisite ? "text-warning" : "text-ink-muted",
                            )}
                          >
                            {latePrerequisite ? (
                              <AlertTriangle className="mt-0.5 size-3 shrink-0" aria-hidden="true" />
                            ) : null}
                            <span className="line-clamp-2">Requiere: {prerequisites}</span>
                          </span>
                        ) : (
                          <span className="text-[10px] text-ink-faint">Sin prerrequisitos</span>
                        )}
                      </button>
                    );
                  })}
                </div>
              )}
            </section>
          );
        })}
      </div>
    </div>
  );
}
