import type {
  InstitutionDto,
  SectionDto,
  Weekday,
} from "./types";

export const WEEKDAYS: { value: Weekday; label: string }[] = [
  { value: "Monday", label: "Lunes" },
  { value: "Tuesday", label: "Martes" },
  { value: "Wednesday", label: "Miércoles" },
  { value: "Thursday", label: "Jueves" },
  { value: "Friday", label: "Viernes" },
  { value: "Saturday", label: "Sábado" },
  { value: "Sunday", label: "Domingo" },
];

export function weekdayLabel(weekday: Weekday): string {
  return WEEKDAYS.find((item) => item.value === weekday)?.label ?? weekday;
}

export function splitList(value: string): string[] {
  return value
    .split(",")
    .map((item) => item.trim())
    .filter(Boolean);
}

export function splitNumbers(value: string): number[] {
  return splitList(value).map(Number);
}

export function defaultLayout(weeklyPeriods: number): number[] | null {
  switch (weeklyPeriods) {
    case 1:
      return [1];
    case 2:
      return [2];
    case 3:
      return [3];
    case 4:
      return [2, 2];
    case 5:
      return [3, 2];
    case 6:
      return [2, 2, 2];
    default:
      return null;
  }
}

export function sectionLayout(section: SectionDto): number[] | null {
  const base = defaultLayout(section.weeklyPeriods);
  if (!base) return null;

  const override = section.sessionLayoutOverride;
  if (!override || override.length === 0) return base;

  const valid =
    override.every((periods) => periods >= 1 && periods <= 3) &&
    override.reduce((sum, periods) => sum + periods, 0) === section.weeklyPeriods;

  return valid ? override : base;
}

export function storageLabel(storage: string): string {
  switch (storage) {
    case "sqlite":
      return "SQLite local";
    case "memory":
      return "Memoria temporal";
    default:
      return storage;
  }
}

export function savedAtLabel(date: Date | null): string {
  if (!date) return "Sincronizado";
  const time = date.toLocaleTimeString("es", {
    hour: "2-digit",
    minute: "2-digit",
    hour12: false,
  });
  return `Guardado ${time}`;
}

export function subjectName(institution: InstitutionDto, id: string | null): string {
  if (!id) return "—";
  return institution.subjects.find((subject) => subject.id === id)?.name ?? id;
}

export function areaName(institution: InstitutionDto, id: string): string {
  return institution.areas.find((area) => area.id === id)?.name ?? id;
}

export function teacherName(institution: InstitutionDto, id: string): string {
  return institution.teachers.find((teacher) => teacher.id === id)?.name ?? id;
}

export function spaceName(institution: InstitutionDto, id: string): string {
  return institution.spaces.find((space) => space.id === id)?.name ?? id;
}

export function cohortName(institution: InstitutionDto, id: string): string {
  return institution.cohorts.find((cohort) => cohort.id === id)?.name ?? id;
}

export function groupOrdinal(institution: InstitutionDto, groupId: string): number | null {
  const group = institution.studentGroups.find((item) => item.id === groupId);
  if (!group) return null;
  const siblings = institution.studentGroups.filter(
    (item) => item.cohortId === group.cohortId,
  );
  return siblings.findIndex((item) => item.id === groupId) + 1;
}

export function groupLabel(institution: InstitutionDto, id: string): string {
  const group = institution.studentGroups.find((item) => item.id === id);
  if (!group) return id;
  const ordinal = groupOrdinal(institution, id) ?? 1;
  return `${cohortName(institution, group.cohortId)} · G${ordinal} (${group.size})`;
}

export function sectionLabel(institution: InstitutionDto, sectionId: string): string {
  const section = institution.sections.find((item) => item.id === sectionId);
  if (!section) return sectionId;
  const subject = subjectName(institution, section.subjectId);
  const groups = section.studentGroupIds
    .map((id) => {
      const group = institution.studentGroups.find((item) => item.id === id);
      if (!group) return id;
      const ordinal = groupOrdinal(institution, id) ?? 1;
      return `${cohortName(institution, group.cohortId)} G${ordinal}`;
    })
    .join(", ");

  return groups ? `${subject} · ${groups}` : `${subject} · ${section.irregularStudents} irreg.`;
}

export function percent(value: number): string {
  return `${(value * 100).toFixed(1)}%`;
}

export function humanizeMessage(institution: InstitutionDto, message: string): string {
  const replacements: [string, string][] = [
    ...institution.sections.map((section): [string, string] => [
      section.id,
      sectionLabel(institution, section.id),
    ]),
    ...institution.studentGroups.map((group): [string, string] => [
      group.id,
      groupLabel(institution, group.id),
    ]),
    ...institution.subjects.map((subject): [string, string] => [subject.id, subject.name]),
    ...institution.spaces.map((space): [string, string] => [space.id, space.name]),
    ...institution.teachers.map((teacher): [string, string] => [teacher.id, teacher.name]),
    ...institution.areas.map((area): [string, string] => [area.id, area.name]),
    ...institution.cohorts.map((cohort): [string, string] => [cohort.id, cohort.name]),
  ].sort((left, right) => right[0].length - left[0].length);

  let result = message;
  for (const [id, label] of replacements) {
    if (!id) continue;
    result = result.split(`'${id}'`).join(`'${label}'`);
    result = result.split(`${id}#`).join(`${label}#`);
  }
  return result;
}

export function nextId(items: { id: string }[], prefix: string): string {
  let index = 1;
  while (items.some((item) => item.id === `${prefix}-${index}`)) index += 1;
  return `${prefix}-${index}`;
}
