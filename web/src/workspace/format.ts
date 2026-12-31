import type { GroupDto, InstitutionDto, Weekday } from "./types";

export const WEEKDAYS: { value: Weekday; label: string }[] = [
  { value: "Monday", label: "Lunes" },
  { value: "Tuesday", label: "Martes" },
  { value: "Wednesday", label: "Miércoles" },
  { value: "Thursday", label: "Jueves" },
  { value: "Friday", label: "Viernes" },
  { value: "Saturday", label: "Sábado" },
  { value: "Sunday", label: "Domingo" },
];

export const MAX_SESSION_PERIODS = 3;

export function weekdayLabel(weekday: Weekday): string {
  return WEEKDAYS.find((item) => item.value === weekday)?.label ?? weekday;
}

export function splitList(value: string): string[] {
  return value
    .split(/[,;]/)
    .map((item) => item.trim())
    .filter(Boolean);
}

export function derivedLayout(weeklyPeriods: number): number[] | null {
  if (weeklyPeriods <= 0) return null;
  const sessionCount = Math.ceil(weeklyPeriods / MAX_SESSION_PERIODS);
  const base = Math.floor(weeklyPeriods / sessionCount);
  const remainder = weeklyPeriods % sessionCount;
  return Array.from({ length: sessionCount }, (_, index) => base + (index < remainder ? 1 : 0));
}

export function groupLayout(group: GroupDto): number[] | null {
  const base = derivedLayout(group.weeklyPeriods);
  if (!base) return null;
  const override = group.sessionLayoutOverride;
  if (!override || override.length === 0) return base;
  const valid =
    override.every((periods) => periods >= 1 && periods <= MAX_SESSION_PERIODS) &&
    override.reduce((sum, periods) => sum + periods, 0) === group.weeklyPeriods;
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

export function teacherName(institution: InstitutionDto, id: string | null): string {
  if (!id) return "Sin docente";
  return institution.teachers.find((teacher) => teacher.id === id)?.name ?? id;
}

export function spaceName(institution: InstitutionDto, id: string): string {
  return institution.spaces.find((space) => space.id === id)?.name ?? id;
}

export function groupLabel(institution: InstitutionDto, groupId: string): string {
  const group = institution.groups.find((item) => item.id === groupId);
  if (!group) return groupId;
  return `${subjectName(institution, group.subjectId)} · ${group.id} (${group.shift})`;
}

export function percent(value: number): string {
  return `${(value * 100).toFixed(1)}%`;
}

export function humanizeMessage(institution: InstitutionDto, message: string): string {
  const replacements: [string, string][] = [
    ...institution.groups.map((group): [string, string] => [
      group.id,
      groupLabel(institution, group.id),
    ]),
    ...institution.subjects.map((subject): [string, string] => [subject.id, subject.name]),
    ...institution.spaces.map((space): [string, string] => [space.id, space.name]),
    ...institution.teachers.map((teacher): [string, string] => [teacher.id, teacher.name]),
    ...institution.areas.map((area): [string, string] => [area.id, area.name]),
  ].sort((left, right) => right[0].length - left[0].length);

  let result = message;
  for (const [id, label] of replacements) {
    if (!id) continue;
    result = result.split(`'${id}'`).join(`'${label}'`);
    result = result.split(`${id}#`).join(`${label}#`);
  }
  return result;
}

export function findGroupIdInMessage(institution: InstitutionDto, message: string): string | null {
  const sorted = [...institution.groups].sort((left, right) => right.id.length - left.id.length);
  for (const group of sorted) {
    if (!group.id) continue;
    if (message.includes(`'${group.id}'`) || message.includes(`${group.id}#`)) {
      return group.id;
    }
  }
  return null;
}

export function nextId(items: { id: string }[], prefix: string): string {
  let index = 1;
  while (items.some((item) => item.id === `${prefix}-${index}`)) index += 1;
  return `${prefix}-${index}`;
}
