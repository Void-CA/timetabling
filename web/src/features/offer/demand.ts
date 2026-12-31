import type { CurriculumEntryDto, InstitutionDto } from "../../workspace/types";

export interface DemandRow {
  year: number;
  subjectId: string;
  entries: CurriculumEntryDto[];
  programs: string[];
}

export function demandKey(subjectId: string, year: number): string {
  return `${year}:${subjectId}`;
}

/**
 * Materias activas del cuatrimestre de la oferta a partir de la malla.
 * Una misma materia en el mismo año y cuatrimestre se comparte entre carreras;
 * si cambia el año, queda una fila separada.
 */
export function demandRows(institution: InstitutionDto): DemandRow[] {
  const programById = new Map(institution.programs.map((program) => [program.id, program]));
  const rows = new Map<string, DemandRow>();

  for (const entry of institution.curriculum) {
    if (entry.term !== institution.offerTerm) continue;
    const key = demandKey(entry.subjectId, entry.year);
    const existing = rows.get(key);
    if (existing) {
      existing.entries.push(entry);
    } else {
      rows.set(key, {
        year: entry.year,
        subjectId: entry.subjectId,
        entries: [entry],
        programs: [],
      });
    }
  }

  for (const row of rows.values()) {
    row.programs = Array.from(
      new Set(
        row.entries
          .map((entry) => programById.get(entry.programId)?.name ?? entry.programId)
          .filter(Boolean),
      ),
    ).sort((left, right) => left.localeCompare(right, "es"));
  }

  return Array.from(rows.values()).sort((left, right) => {
    if (left.year !== right.year) return left.year - right.year;
    return left.subjectId.localeCompare(right.subjectId, "es");
  });
}
