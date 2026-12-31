import type { AreaDto, CurriculumEntryDto, InstitutionDto } from "../../workspace/types";

export function slugify(value: string): string {
  const base = value
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "")
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-+|-+$/g, "");
  return base || "area";
}

export function makeArea(
  areas: AreaDto[],
  rawName: string,
): { area?: AreaDto; error?: string } {
  const name = rawName.trim();
  if (!name) return { error: "El nombre del área no puede estar vacío." };
  if (areas.some((area) => area.name.trim().toLowerCase() === name.toLowerCase())) {
    return { error: `Ya existe un área llamada «${name}».` };
  }
  const base = slugify(name);
  let id = base;
  let suffix = 2;
  while (areas.some((area) => area.id === id)) {
    id = `${base}-${suffix}`;
    suffix += 1;
  }
  return { area: { id, name } };
}

export function resolveOrCreateArea(
  areas: AreaDto[],
  rawName: string,
): { areas: AreaDto[]; areaId: string } {
  const name = rawName.trim();
  const normalized = name.toLowerCase();
  const existing = areas.find(
    (area) => area.id.toLowerCase() === normalized || area.name.toLowerCase() === normalized,
  );
  if (existing) return { areas, areaId: existing.id };

  const created = makeArea(areas, name);
  if (!created.area) {
    return { areas, areaId: areas[0]?.id ?? "" };
  }
  return { areas: [...areas, created.area], areaId: created.area.id };
}

export function addAreaForSubject(
  institution: InstitutionDto,
  subjectId: string,
  rawName: string,
): { institution?: InstitutionDto; areaId?: string; error?: string } {
  const result = makeArea(institution.areas, rawName);
  if (result.error || !result.area) {
    return { error: result.error ?? "No se pudo crear el área." };
  }
  const area = result.area;
  return {
    areaId: area.id,
    institution: {
      ...institution,
      areas: [...institution.areas, area],
      subjects: institution.subjects.map((subject) =>
        subject.id === subjectId ? { ...subject, areaId: area.id } : subject,
      ),
    },
  };
}

export function entriesForProgram(
  institution: InstitutionDto,
  programId: string,
): CurriculumEntryDto[] {
  return institution.curriculum.filter((entry) => entry.programId === programId);
}

export function entryFor(
  institution: InstitutionDto,
  programId: string,
  subjectId: string,
): CurriculumEntryDto | null {
  return (
    institution.curriculum.find(
      (entry) => entry.programId === programId && entry.subjectId === subjectId,
    ) ?? null
  );
}

/**
 * Comprueba si agregar `prerequisiteId` como prerrequisito de `subjectId`
 * crea un ciclo: ocurre cuando el prerrequisito ya depende (directa o
 * transitivamente) de la materia.
 */
export function wouldCreateCycle(
  entries: CurriculumEntryDto[],
  subjectId: string,
  prerequisiteId: string,
): boolean {
  if (subjectId === prerequisiteId) return true;
  const bySubject = new Map(entries.map((entry) => [entry.subjectId, entry]));
  const pending = [prerequisiteId];
  const visited = new Set<string>();

  while (pending.length > 0) {
    const current = pending.pop()!;
    if (current === subjectId) return true;
    if (visited.has(current)) continue;
    visited.add(current);
    const entry = bySubject.get(current);
    if (entry) pending.push(...entry.prerequisites);
  }

  return false;
}

export const AREA_COLORS = [
  "#146b49",
  "#2563eb",
  "#b45309",
  "#7c3aed",
  "#be123c",
  "#0e7490",
  "#4d7c0f",
  "#a21caf",
];

export function areaColor(areaId: string, areas: AreaDto[]): string {
  const index = areas.findIndex((area) => area.id === areaId);
  if (index < 0) return "#7d8a84";
  return AREA_COLORS[index % AREA_COLORS.length];
}

export const PROGRAM_YEARS = 5;
export const TERMS_PER_YEAR = 3;

/** Cuatrimestres válidos del año: 1–3 en años 1–4; solo 1 en 5º año. */
export function termsForYear(year: number): number[] {
  return year === 5 ? [1] : [1, 2, 3];
}

export function validPlacement(year: number, term: number): boolean {
  return year >= 1 && year <= PROGRAM_YEARS && termsForYear(year).includes(term);
}

/** Posición global de una materia en la malla (1..13). */
export function placementIndex(year: number, term: number): number {
  return (year - 1) * TERMS_PER_YEAR + term;
}

export function termTitle(year: number, term: number): string {
  return `Año ${year} · Cuatrimestre ${term}`;
}

export function entryTitle(year: number, term: number): string {
  return `${year}º año · C${term}`;
}

export function isLatePrerequisite(
  prerequisite: Pick<CurriculumEntryDto, "year" | "term">,
  entry: Pick<CurriculumEntryDto, "year" | "term">,
): boolean {
  return placementIndex(prerequisite.year, prerequisite.term) >= placementIndex(entry.year, entry.term);
}

export function truncateLabel(value: string, max: number): string {
  if (value.length <= max) return value;
  return `${value.slice(0, Math.max(0, max - 1))}…`;
}
