import { Search } from "lucide-react";
import { useState } from "react";
import { percent, groupLabel, subjectName } from "../../../workspace/format";
import type { EvaluationDto, InstitutionDto } from "../../../workspace/types";
import { cx } from "../../../ui/cx";
import { DataTable } from "../../../ui/DataTable";
import { inputClass } from "../../../ui/Field";

export function CoverageTable({
  institution,
  evaluation,
}: {
  institution: InstitutionDto;
  evaluation: EvaluationDto;
}) {
  const [query, setQuery] = useState("");
  const [onlyPending, setOnlyPending] = useState(false);
  const normalizedQuery = query.trim().toLowerCase();

  const rows = evaluation.coverage
    .filter((group) => {
      if (onlyPending && group.unplacedSessions === 0) return false;
      if (!normalizedQuery) return true;
      const label = `${groupLabel(institution, group.groupId)} ${subjectName(institution, group.subjectId)} ${group.groupId}`;
      return label.toLowerCase().includes(normalizedQuery);
    })
    .map((group) => ({
      key: group.groupId,
      cells: [
        groupLabel(institution, group.groupId),
        subjectName(institution, group.subjectId),
        `${group.scheduledSessions}/${group.requiredSessions}`,
        `${group.scheduledPeriods}/${group.requiredPeriods}`,
        group.unplacedSessions,
        percent(group.completionRatio),
      ],
      className:
        group.unplacedSessions > 0
          ? "bg-warning-bg/40 transition-colors hover:bg-warning-bg/70"
          : undefined,
    }));

  return (
    <div className="grid gap-3">
      <div className="flex flex-wrap items-center gap-2">
        <div className="relative min-w-[200px] flex-1">
          <Search
            className="pointer-events-none absolute left-2.5 top-1/2 size-3.5 -translate-y-1/2 text-ink-faint"
            aria-hidden="true"
          />
          <input
            type="search"
            className={cx(inputClass, "h-8 pl-8 text-xs")}
            placeholder="Buscar grupo o materia…"
            aria-label="Buscar cobertura"
            value={query}
            onChange={(event) => setQuery(event.target.value)}
          />
        </div>
        <label className="inline-flex cursor-pointer items-center gap-1.5 rounded-lg border border-line bg-surface px-2.5 py-1.5 text-xs text-ink-muted">
          <input
            type="checkbox"
            className="size-3.5"
            checked={onlyPending}
            onChange={(event) => setOnlyPending(event.target.checked)}
          />
          Solo con sesiones sin ubicar (
          {evaluation.coverage.filter((group) => group.unplacedSessions > 0).length})
        </label>
      </div>
      {rows.length === 0 ? (
        <p className="rounded-xl border border-line bg-surface-soft px-3 py-4 text-xs text-ink-faint">
          Sin grupos que coincidan con los filtros.
        </p>
      ) : (
        <DataTable
          headers={["Grupo", "Materia", "Sesiones", "Períodos", "Sin ubicar", "Cobertura"]}
          rows={rows}
        />
      )}
    </div>
  );
}
