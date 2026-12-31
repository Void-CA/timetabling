import { MapPin, Search, X } from "lucide-react";
import { useState } from "react";
import {
  WEEKDAYS,
  groupLabel,
  groupLayout,
  subjectName,
  teacherName,
} from "../../../workspace/format";
import type {
  InstitutionDto,
  GroupDto,
  SessionAssignmentDto,
  WeeklyPlanDto,
} from "../../../workspace/types";
import { Badge } from "../../../ui/Badge";
import { Button } from "../../../ui/Button";
import { cx } from "../../../ui/cx";
import { compactSelectClass, compactTimeClass, inputClass } from "../../../ui/Field";

interface PlanEditorProps {
  institution: InstitutionDto;
  plan: WeeklyPlanDto;
  onChange: (plan: WeeklyPlanDto) => void;
  focusGroupId?: string | null;
  onClearFocus?: () => void;
}

export function PlanEditor({
  institution,
  plan,
  onChange,
  focusGroupId,
  onClearFocus,
}: PlanEditorProps) {
  const [query, setQuery] = useState("");
  const [onlyUnplaced, setOnlyUnplaced] = useState(false);

  const findAssignment = (groupId: string, sessionIndex: number) =>
    plan.assignments.findIndex(
      (assignment) =>
        assignment.groupId === groupId && assignment.sessionIndex === sessionIndex,
    );

  const updateAssignment = (index: number, patch: Partial<SessionAssignmentDto>) => {
    onChange({
      assignments: plan.assignments.map((assignment, current) =>
        current === index ? { ...assignment, ...patch } : assignment,
      ),
    });
  };

  const removeAssignment = (groupId: string, sessionIndex: number) => {
    onChange({
      assignments: plan.assignments.filter(
        (assignment) =>
          !(assignment.groupId === groupId && assignment.sessionIndex === sessionIndex),
      ),
    });
  };

  const placeAssignment = (group: GroupDto, sessionIndex: number) => {
    const weekday =
      WEEKDAYS.find((day) => !institution.calendar.excludedWeekdays.includes(day.value))
        ?.value ?? "Monday";
    const start = institution.calendar.pattern.start;

    onChange({
      assignments: [
        ...plan.assignments,
        {
          groupId: group.id,
          sessionIndex,
          weekday,
          start,
          spaceId: institution.spaces[0]?.id ?? "",
          teacherId: group.teacherId ?? institution.teachers[0]?.id ?? "",
        },
      ],
    });
  };

  const allRequired = institution.groups.flatMap((group) => {
    const layout = groupLayout(group) ?? [];
    return layout.map((periods, sessionIndex) => ({
      groupId: group.id,
      sessionIndex,
      periods,
    }));
  });
  const unplacedCount = allRequired.filter(
    ({ groupId, sessionIndex }) => findAssignment(groupId, sessionIndex) < 0,
  ).length;

  const normalizedQuery = query.trim().toLowerCase();
  const groups = institution.groups
    .map((group) => {
      const layout = groupLayout(group) ?? [];
      const searchable = [
        groupLabel(institution, group.id),
        subjectName(institution, group.subjectId),
        group.id,
        group.teacherId ? teacherName(institution, group.teacherId) : "",
      ]
        .join(" ")
        .toLowerCase();
      const sessions = layout
        .map((periods, sessionIndex) => ({ periods, sessionIndex }))
        .filter(({ sessionIndex }) => {
          if (focusGroupId && group.id !== focusGroupId) return false;
          if (normalizedQuery && !searchable.includes(normalizedQuery)) return false;
          if (onlyUnplaced && findAssignment(group.id, sessionIndex) >= 0) return false;
          return true;
        });
      return { group, sessions, total: layout.length };
    })
    .filter((group) => group.sessions.length > 0);

  const requiredKeys = new Set(
    allRequired.map((session) => `${session.groupId}#${session.sessionIndex}`),
  );
  const extraAssignments = plan.assignments
    .map((assignment, index) => ({ assignment, index }))
    .filter(
      ({ assignment }) =>
        !requiredKeys.has(`${assignment.groupId}#${assignment.sessionIndex}`),
    );

  const totalRequired = allRequired.length;

  return (
    <div className="grid gap-4">
      {totalRequired === 0 ? (
        <p className="text-sm text-ink-faint">Agregá grupos para definir sesiones.</p>
      ) : (
        <>
          <div className="flex flex-wrap items-center gap-2">
            <div className="relative min-w-[200px] flex-1">
              <Search
                className="pointer-events-none absolute left-2.5 top-1/2 size-3.5 -translate-y-1/2 text-ink-faint"
                aria-hidden="true"
              />
              <input
                type="search"
                className={cx(inputClass, "h-8 pl-8 text-xs")}
                placeholder="Buscar por materia, grupo, cohorte o docente…"
                aria-label="Buscar sesiones"
                value={query}
                onChange={(event) => setQuery(event.target.value)}
              />
            </div>
            <label className="inline-flex cursor-pointer items-center gap-1.5 rounded-lg border border-line bg-surface px-2.5 py-1.5 text-xs text-ink-muted">
              <input
                type="checkbox"
                className="size-3.5"
                checked={onlyUnplaced}
                onChange={(event) => setOnlyUnplaced(event.target.checked)}
              />
              Solo sin ubicar ({unplacedCount})
            </label>
            {focusGroupId ? (
              <button
                type="button"
                className="inline-flex cursor-pointer items-center gap-1.5 rounded-full border border-brand-200 bg-brand-50 px-2.5 py-1.5 text-xs font-semibold text-brand-800"
                onClick={onClearFocus}
                title="Quitar filtro de grupo"
              >
                {groupLabel(institution, focusGroupId)}
                <X className="size-3.5" aria-hidden="true" />
              </button>
            ) : null}
          </div>

          {groups.length === 0 ? (
            <p className="rounded-xl border border-line bg-surface-soft px-3 py-4 text-xs text-ink-faint">
              {onlyUnplaced
                ? "No quedan sesiones sin ubicar con los filtros actuales."
                : "Sin sesiones que coincidan con la búsqueda."}
            </p>
          ) : (
            <div className="grid gap-3">
              {groups.map(({ group, sessions, total }) => {
                const placed = sessions.filter(
                  ({ sessionIndex }) => findAssignment(group.id, sessionIndex) >= 0,
                ).length;
                return (
                  <section
                    key={group.id}
                    className="grid gap-1.5 rounded-xl border border-line bg-surface-soft p-2.5"
                  >
                    <header className="flex flex-wrap items-center justify-between gap-2 px-1">
                      <div className="grid min-w-0 gap-0.5">
                        <strong className="truncate text-[13px] font-semibold text-ink">
                          {subjectName(institution, group.subjectId)}
                        </strong>
                        <span className="truncate text-[11px] text-ink-faint">
                          {groupLabel(institution, group.id)} · {group.id}
                        </span>
                      </div>
                      <Badge tone={placed === total ? "success" : "neutral"}>
                        {placed}/{total} ubicadas
                      </Badge>
                    </header>

                    <div className="grid gap-1.5">
                      {sessions.map(({ periods, sessionIndex }) => {
                        const index = findAssignment(group.id, sessionIndex);
                        const assignment = index >= 0 ? plan.assignments[index] : null;
                        return (
                          <div
                            className="flex flex-wrap items-center gap-2 rounded-lg border border-line bg-surface px-2.5 py-2"
                            key={sessionIndex}
                          >
                            <div className="grid min-w-[104px] flex-1 basis-28 gap-0.5 text-xs text-ink-muted">
                              <strong className="text-[12px] font-semibold text-ink">
                                Sesión #{sessionIndex + 1}
                              </strong>
                              <span className="text-[11px] text-ink-faint">
                                {periods} período{periods === 1 ? "" : "s"}
                              </span>
                            </div>

                            {assignment ? (
                              <>
                                <div className="w-[106px] flex-none">
                                  <select
                                    className={compactSelectClass}
                                    aria-label="Día de la sesión"
                                    value={assignment.weekday}
                                    onChange={(event) =>
                                      updateAssignment(index, {
                                        weekday: event.target
                                          .value as SessionAssignmentDto["weekday"],
                                      })
                                    }
                                  >
                                    {WEEKDAYS.map((day) => (
                                      <option key={day.value} value={day.value}>
                                        {day.label}
                                      </option>
                                    ))}
                                  </select>
                                </div>
                                <div className="w-[94px] flex-none">
                                  <input
                                    type="time"
                                    className={compactTimeClass}
                                    aria-label="Hora de inicio"
                                    value={assignment.start}
                                    onChange={(event) =>
                                      updateAssignment(index, { start: event.target.value })
                                    }
                                  />
                                </div>
                                <div className="min-w-[110px] flex-1 basis-28">
                                  <select
                                    className={compactSelectClass}
                                    aria-label="Espacio"
                                    value={assignment.spaceId}
                                    onChange={(event) =>
                                      updateAssignment(index, { spaceId: event.target.value })
                                    }
                                  >
                                    {institution.spaces.map((space) => (
                                      <option key={space.id} value={space.id}>
                                        {space.name}
                                      </option>
                                    ))}
                                  </select>
                                </div>
                                <div className="min-w-[120px] flex-1 basis-32">
                                  <select
                                    className={compactSelectClass}
                                    aria-label="Docente"
                                    value={assignment.teacherId}
                                    onChange={(event) =>
                                      updateAssignment(index, { teacherId: event.target.value })
                                    }
                                  >
                                    {institution.teachers.map((teacher) => (
                                      <option key={teacher.id} value={teacher.id}>
                                        {teacher.name}
                                      </option>
                                    ))}
                                  </select>
                                </div>
                                <Button
                                  variant="ghostDanger"
                                  size="iconSm"
                                  aria-label="Quitar ubicación"
                                  onClick={() => removeAssignment(group.id, sessionIndex)}
                                >
                                  <X className="size-3.5" aria-hidden="true" />
                                </Button>
                              </>
                            ) : (
                              <div className="flex flex-1 basis-full flex-wrap items-center justify-end gap-2 sm:basis-auto">
                                <Badge tone="warning">Sin ubicar</Badge>
                                <Button
                                  variant="soft"
                                  size="sm"
                                  onClick={() => placeAssignment(group, sessionIndex)}
                                >
                                  <MapPin className="size-3.5" aria-hidden="true" />
                                  Ubicar
                                </Button>
                              </div>
                            )}
                          </div>
                        );
                      })}
                    </div>
                  </section>
                );
              })}
            </div>
          )}
        </>
      )}

      {extraAssignments.length > 0 ? (
        <section className="grid gap-2.5 border-t border-line pt-4">
          <div className="grid gap-1">
            <h4 className="text-sm font-semibold text-ink">Asignaciones huérfanas</h4>
            <p className="text-xs leading-relaxed text-ink-faint">
              Estas asignaciones ya no corresponden a ninguna sesión requerida.
            </p>
          </div>
          {extraAssignments.map(({ assignment, index }) => (
            <div
              className="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-dashed border-line bg-surface-soft px-3 py-2 text-xs text-ink-muted"
              key={index}
            >
              <span>
                {groupLabel(institution, assignment.groupId)} · sesión #
                {assignment.sessionIndex + 1} · {assignment.weekday} {assignment.start}
              </span>
              <Button
                variant="ghostDanger"
                size="iconSm"
                aria-label="Eliminar asignación huérfana"
                onClick={() =>
                  onChange({
                    assignments: plan.assignments.filter((_, current) => current !== index),
                  })
                }
              >
                <X className="size-3.5" aria-hidden="true" />
              </Button>
            </div>
          ))}
        </section>
      ) : null}
    </div>
  );
}
