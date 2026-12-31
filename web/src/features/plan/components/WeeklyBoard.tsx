import { Fragment, useState, type DragEvent } from "react";
import { GripVertical, X } from "lucide-react";
import {
  WEEKDAYS,
  groupLabel,
  groupLayout,
  spaceName,
  subjectName,
  teacherName,
} from "../../../workspace/format";
import type {
  CalendarDto,
  InstitutionDto,
  GroupDto,
  SessionAssignmentDto,
  TemporalBlockDto,
  WeeklyPlanDto,
  Weekday,
} from "../../../workspace/types";
import { Badge } from "../../../ui/Badge";
import { Button } from "../../../ui/Button";
import { cx } from "../../../ui/cx";
import { compactSelectClass, compactTimeClass } from "../../../ui/Field";

interface WeeklyBoardProps {
  institution: InstitutionDto;
  calendar: CalendarDto;
  plan: WeeklyPlanDto;
  blocks: TemporalBlockDto[];
  onChange: (plan: WeeklyPlanDto) => void;
}

interface DragPayload {
  groupId: string;
  sessionIndex: number;
}

interface RequiredSession {
  groupId: string;
  sessionIndex: number;
  periods: number;
}

interface BoardEntry {
  assignment: SessionAssignmentDto;
  group: GroupDto | undefined;
  periods: number;
  end: string | null;
}

const DRAG_MIME = "application/x-timetabling-session";

function sessionKey(groupId: string, sessionIndex: number): string {
  return `${groupId}#${sessionIndex}`;
}

function readPayload(event: DragEvent): DragPayload | null {
  const raw =
    event.dataTransfer.getData(DRAG_MIME) || event.dataTransfer.getData("text/plain");
  if (!raw) return null;
  try {
    const parsed = JSON.parse(raw) as Partial<DragPayload>;
    if (typeof parsed.groupId === "string" && typeof parsed.sessionIndex === "number") {
      return { groupId: parsed.groupId, sessionIndex: parsed.sessionIndex };
    }
  } catch {
    // payload inválido: ignorar
  }
  return null;
}

export function WeeklyBoard({
  institution,
  calendar,
  plan,
  blocks,
  onChange,
}: WeeklyBoardProps) {
  const [selectedKey, setSelectedKey] = useState<string | null>(null);
  const [hoverCell, setHoverCell] = useState<string | null>(null);

  const activeDays = WEEKDAYS.filter(
    (day) => !calendar.excludedWeekdays.includes(day.value),
  );
  const academicBlocks = blocks.filter((block) => block.kind === "academic");
  const rowIndexByStart = new Map(
    academicBlocks.map((block, index) => [block.start, index] as const),
  );
  const activeDayValues = new Set(activeDays.map((day) => day.value));

  const required: RequiredSession[] = institution.groups.flatMap((group) => {
    const layout = groupLayout(group) ?? [];
    return layout.map((periods, sessionIndex) => ({
      groupId: group.id,
      sessionIndex,
      periods,
    }));
  });
  const assignedKeys = new Set(
    plan.assignments.map((assignment) =>
      sessionKey(assignment.groupId, assignment.sessionIndex),
    ),
  );
  const unplaced = required.filter(
    (session) => !assignedKeys.has(sessionKey(session.groupId, session.sessionIndex)),
  );

  const sectionById = new Map(institution.groups.map((group) => [group.id, group]));
  const entries: BoardEntry[] = plan.assignments.map((assignment) => {
    const group = sectionById.get(assignment.groupId);
    const layout = group ? (groupLayout(group) ?? []) : [];
    const periods = layout[assignment.sessionIndex] ?? 1;
    const rowIndex = rowIndexByStart.get(assignment.start);
    const end =
      rowIndex !== undefined && rowIndex + periods <= academicBlocks.length
        ? academicBlocks[rowIndex + periods - 1].end
        : null;
    return { assignment, group, periods, end };
  });

  const selectedAssignment = plan.assignments.find(
    (assignment) =>
      sessionKey(assignment.groupId, assignment.sessionIndex) === selectedKey,
  );

  const onGrid = entries.filter(
    (entry) =>
      activeDayValues.has(entry.assignment.weekday) &&
      rowIndexByStart.has(entry.assignment.start) &&
      entry.group !== undefined,
  );
  const offGrid = entries.filter(
    (entry) =>
      !activeDayValues.has(entry.assignment.weekday) ||
      !rowIndexByStart.has(entry.assignment.start) ||
      entry.group === undefined,
  );

  const slotOffsets = new Map<string, number>();
  const slotCounts = new Map<string, number>();
  for (const entry of onGrid) {
    const slot = `${entry.assignment.weekday}|${entry.assignment.start}`;
    const offset = slotCounts.get(slot) ?? 0;
    slotCounts.set(slot, offset + 1);
    slotOffsets.set(
      sessionKey(entry.assignment.groupId, entry.assignment.sessionIndex),
      offset,
    );
  }

  const updateAssignment = (key: string, patch: Partial<SessionAssignmentDto>) => {
    onChange({
      assignments: plan.assignments.map((assignment) =>
        sessionKey(assignment.groupId, assignment.sessionIndex) === key
          ? { ...assignment, ...patch }
          : assignment,
      ),
    });
  };

  const removeAssignment = (key: string) => {
    onChange({
      assignments: plan.assignments.filter(
        (assignment) => sessionKey(assignment.groupId, assignment.sessionIndex) !== key,
      ),
    });
    if (selectedKey === key) setSelectedKey(null);
  };

  const placeSession = (payload: DragPayload, weekday: Weekday, start: string) => {
    const key = sessionKey(payload.groupId, payload.sessionIndex);
    const existing = plan.assignments.find(
      (assignment) => sessionKey(assignment.groupId, assignment.sessionIndex) === key,
    );
    if (existing) {
      updateAssignment(key, { weekday, start });
      return;
    }
    const group = sectionById.get(payload.groupId);
    const sibling = plan.assignments.find(
      (assignment) => assignment.groupId === payload.groupId,
    );
    onChange({
      assignments: [
        ...plan.assignments,
        {
          groupId: payload.groupId,
          sessionIndex: payload.sessionIndex,
          weekday,
          start,
          spaceId: sibling?.spaceId ?? institution.spaces[0]?.id ?? "",
          teacherId:
            sibling?.teacherId ?? group?.teacherId ?? institution.teachers[0]?.id ?? "",
        },
      ],
    });
    setSelectedKey(key);
  };

  const onDragStart = (event: DragEvent, payload: DragPayload) => {
    const serialized = JSON.stringify(payload);
    event.dataTransfer.setData(DRAG_MIME, serialized);
    event.dataTransfer.setData("text/plain", serialized);
    event.dataTransfer.effectAllowed = "move";
  };

  const defaultDay = activeDays[0]?.value ?? "Monday";
  const defaultStart = academicBlocks[0]?.start ?? calendar.pattern.start;

  if (activeDays.length === 0) {
    return <p className="text-sm text-ink-faint">No hay días activos en el calendario.</p>;
  }

  return (
    <div className="grid items-start gap-4 xl:grid-cols-[minmax(0,1fr)_290px]">
      <div className="grid min-w-0 gap-3">
        <p className="text-xs leading-relaxed text-ink-muted">
          Arrastrá una sesión sin ubicar a la grilla para colocarla, o arrastrá una tarjeta
          ya ubicada para moverla de día u hora. Hacé clic en una tarjeta para editar
          espacio, docente, hora o quitarla.
        </p>

        {selectedAssignment ? (
          <section className="flex flex-wrap items-end gap-2 rounded-xl border border-brand-200 bg-surface p-3">
            <div className="grid min-w-[160px] flex-1 gap-0.5">
              <span className="text-[11px] font-semibold uppercase tracking-[0.1em] text-ink-faint">
                Sesión seleccionada
              </span>
              <strong className="truncate text-[13px] font-semibold text-ink">
                {groupLabel(institution, selectedAssignment.groupId)} · sesión #
                {selectedAssignment.sessionIndex + 1}
              </strong>
            </div>
            <select
              className={compactSelectClass}
              aria-label="Día de la sesión"
              value={selectedAssignment.weekday}
              onChange={(event) =>
                updateAssignment(selectedKey ?? "", {
                  weekday: event.target.value as Weekday,
                })
              }
            >
              {WEEKDAYS.map((day) => (
                <option key={day.value} value={day.value}>
                  {day.label}
                </option>
              ))}
            </select>
            <input
              type="time"
              className={compactTimeClass}
              aria-label="Hora de inicio"
              value={selectedAssignment.start}
              onChange={(event) =>
                updateAssignment(selectedKey ?? "", { start: event.target.value })
              }
            />
            <select
              className={compactSelectClass}
              aria-label="Espacio"
              value={selectedAssignment.spaceId}
              onChange={(event) =>
                updateAssignment(selectedKey ?? "", { spaceId: event.target.value })
              }
            >
              {institution.spaces.map((space) => (
                <option key={space.id} value={space.id}>
                  {space.name}
                </option>
              ))}
            </select>
            <select
              className={compactSelectClass}
              aria-label="Docente"
              value={selectedAssignment.teacherId}
              onChange={(event) =>
                updateAssignment(selectedKey ?? "", { teacherId: event.target.value })
              }
            >
              {institution.teachers.map((teacher) => (
                <option key={teacher.id} value={teacher.id}>
                  {teacher.name}
                </option>
              ))}
            </select>
            <Button
              variant="ghostDanger"
              size="iconSm"
              aria-label="Quitar ubicación"
              onClick={() => removeAssignment(selectedKey ?? "")}
            >
              <X className="size-3.5" aria-hidden="true" />
            </Button>
          </section>
        ) : null}

        <div className="overflow-x-auto pb-1">
          <div
            className="grid min-w-[720px] gap-1"
            style={{
              gridTemplateColumns: `60px repeat(${activeDays.length}, minmax(132px, 1fr))`,
              gridTemplateRows: `auto repeat(${Math.max(academicBlocks.length, 1)}, 46px)`,
            }}
          >
            <div style={{ gridColumn: 1, gridRow: 1 }} aria-hidden="true" />
            {activeDays.map((day, dayIndex) => {
              const reserved = calendar.reserved.filter(
                (window) => window.weekday === day.value,
              );
              return (
                <header
                  key={day.value}
                  className="grid gap-0.5 rounded-lg border border-line bg-surface-soft px-2 py-1.5"
                  style={{ gridColumn: dayIndex + 2, gridRow: 1 }}
                >
                  <strong className="text-xs font-semibold text-ink">{day.label}</strong>
                  {reserved.length > 0 ? (
                    <span className="text-[10px] font-medium leading-tight text-warning">
                      {reserved
                        .map((window) => `Reserva ${window.start}–${window.end}`)
                        .join(" · ")}
                    </span>
                  ) : null}
                </header>
              );
            })}

            {academicBlocks.map((block, rowIndex) => (
              <Fragment key={block.start}>
                <div
                  className="pt-0.5 text-right text-[10px] font-semibold tabular-nums text-ink-faint"
                  style={{ gridColumn: 1, gridRow: rowIndex + 2 }}
                >
                  {block.start}
                </div>
                {activeDays.map((day, dayIndex) => {
                  const cellKey = `${day.value}:${rowIndex}`;
                  const reserved = calendar.reserved.some(
                    (window) =>
                      window.weekday === day.value &&
                      block.start < window.end &&
                      block.end > window.start,
                  );
                  return (
                    <div
                      key={cellKey}
                      title={reserved ? "Bloque reservado: no se pueden ubicar sesiones" : undefined}
                      style={{ gridColumn: dayIndex + 2, gridRow: rowIndex + 2 }}
                      className={cx(
                        "rounded-md border border-dashed transition-colors",
                        reserved
                          ? "border-warning-line bg-warning-bg/60"
                          : hoverCell === cellKey
                            ? "border-brand-600 bg-brand-50"
                            : "border-line/80 bg-surface-soft/60",
                      )}
                      onDragOver={(event) => {
                        if (reserved) return;
                        event.preventDefault();
                        event.dataTransfer.dropEffect = "move";
                        if (hoverCell !== cellKey) setHoverCell(cellKey);
                      }}
                      onDragLeave={() => {
                        if (hoverCell === cellKey) setHoverCell(null);
                      }}
                      onDrop={(event) => {
                        event.preventDefault();
                        setHoverCell(null);
                        if (reserved) return;
                        const payload = readPayload(event);
                        if (payload) placeSession(payload, day.value, block.start);
                      }}
                    />
                  );
                })}
              </Fragment>
            ))}

            {onGrid.map(({ assignment, group, periods, end }, entryIndex) => {
              const dayIndex = activeDays.findIndex(
                (day) => day.value === assignment.weekday,
              );
              const rowIndex = rowIndexByStart.get(assignment.start) ?? 0;
              const span = Math.max(
                1,
                Math.min(periods, Math.max(academicBlocks.length - rowIndex, 1)),
              );
              const key = sessionKey(assignment.groupId, assignment.sessionIndex);
              const selected = selectedKey === key;
              const offset = slotOffsets.get(key) ?? 0;
              return (
                <button
                  key={`${key}:${entryIndex}`}
                  type="button"
                  draggable
                  onClick={() => setSelectedKey(selected ? null : key)}
                  onDragStart={(event) =>
                    onDragStart(event, {
                      groupId: assignment.groupId,
                      sessionIndex: assignment.sessionIndex,
                    })
                  }
                  onDragOver={(event) => {
                    event.preventDefault();
                    event.dataTransfer.dropEffect = "move";
                    setHoverCell(`${assignment.weekday}:${rowIndex}`);
                  }}
                  onDrop={(event) => {
                    event.preventDefault();
                    setHoverCell(null);
                    const payload = readPayload(event);
                    if (payload && academicBlocks[rowIndex]) {
                      placeSession(
                        payload,
                        assignment.weekday,
                        academicBlocks[rowIndex].start,
                      );
                    }
                  }}
                  title={`${groupLabel(institution, assignment.groupId)} · ${assignment.start} · ${teacherName(institution, assignment.teacherId)}`}
                  className={cx(
                    "relative m-0.5 grid cursor-grab content-start gap-0.5 overflow-hidden rounded-lg border border-l-[3px] px-1.5 py-1 text-left text-[11px] leading-tight",
                    end
                      ? "border-line border-l-brand-600 bg-surface"
                      : "border-danger-line border-l-danger bg-danger-bg",
                    selected && "ring-2 ring-brand-600",
                  )}
                  style={{
                    gridColumn: dayIndex + 2,
                    gridRow: `${rowIndex + 2} / span ${span}`,
                    zIndex: 10 + offset,
                    transform: offset ? `translateX(${offset * 8}px)` : undefined,
                  }}
                >
                  <strong className="truncate font-semibold text-ink">
                    {subjectName(institution, group?.subjectId ?? null)}
                  </strong>
                  <span className="truncate text-ink-muted">
                    {assignment.start}
                    {end ? `–${end}` : ""} · {spaceName(institution, assignment.spaceId)}
                  </span>
                  {span > 1 ? (
                    <span className="truncate text-[10px] text-ink-faint">
                      {groupLabel(institution, assignment.groupId)}
                    </span>
                  ) : null}
                  {!end ? (
                    <span className="truncate text-[10px] font-semibold text-danger">
                      Hora inválida
                    </span>
                  ) : null}
                </button>
              );
            })}
          </div>
        </div>

        {offGrid.length > 0 ? (
          <section className="grid gap-1.5 rounded-xl border border-danger-line bg-danger-bg/50 p-3">
            <h4 className="text-xs font-semibold text-danger">
              Sesiones fuera de la grilla ({offGrid.length})
            </h4>
            <p className="text-[11px] leading-relaxed text-ink-muted">
              Tienen un día excluido o una hora que no coincide con un bloque académico.
              Corregilas desde el editor de sesiones.
            </p>
            <div className="grid gap-1">
              {offGrid.map(({ assignment }, entryIndex) => {
                const key = sessionKey(assignment.groupId, assignment.sessionIndex);
                return (
                  <button
                    key={`${key}:${entryIndex}`}
                    type="button"
                    className={cx(
                      "flex cursor-pointer items-center justify-between gap-2 rounded-lg border border-danger-line bg-surface px-2.5 py-1.5 text-left text-xs",
                      selectedKey === key && "ring-2 ring-brand-600",
                    )}
                    onClick={() => setSelectedKey(key)}
                  >
                    <span className="truncate">
                      {groupLabel(institution, assignment.groupId)} · sesión #
                      {assignment.sessionIndex + 1}
                    </span>
                    <span className="shrink-0 tabular-nums text-ink-faint">
                      {assignment.weekday} {assignment.start}
                    </span>
                  </button>
                );
              })}
            </div>
          </section>
        ) : null}
      </div>

      <aside className="grid content-start gap-2 rounded-xl border border-line bg-surface-soft p-3">
        <div className="flex items-center justify-between gap-2">
          <h4 className="text-xs font-semibold uppercase tracking-[0.1em] text-ink-muted">
            Sin ubicar
          </h4>
          <Badge tone={unplaced.length === 0 ? "success" : "warning"}>
            {unplaced.length}
          </Badge>
        </div>
        {unplaced.length === 0 ? (
          <p className="text-xs leading-relaxed text-ink-faint">
            Todas las sesiones requeridas están ubicadas en la semana.
          </p>
        ) : (
          <>
            <p className="text-[11px] leading-relaxed text-ink-faint">
              Arrastrá una tarjeta a un bloque de la grilla o usá “Ubicar” para colocarla
              al inicio de la jornada.
            </p>
            <div className="grid max-h-[600px] gap-1.5 overflow-y-auto pr-1">
              {unplaced.map((session) => {
                const group = sectionById.get(session.groupId);
                return (
                  <div
                    key={sessionKey(session.groupId, session.sessionIndex)}
                    draggable
                    onDragStart={(event) =>
                      onDragStart(event, {
                        groupId: session.groupId,
                        sessionIndex: session.sessionIndex,
                      })
                    }
                    className="grid cursor-grab gap-1 rounded-lg border border-line bg-surface px-2.5 py-2 text-xs shadow-sm"
                  >
                    <span className="flex items-start gap-1.5">
                      <GripVertical
                        className="mt-0.5 size-3.5 shrink-0 text-ink-faint"
                        aria-hidden="true"
                      />
                      <span className="grid min-w-0 gap-0.5">
                        <strong className="truncate text-[12px] font-semibold text-ink">
                          {subjectName(institution, group?.subjectId ?? null)}
                        </strong>
                        <span className="truncate text-[11px] text-ink-faint">
                          {groupLabel(institution, session.groupId)} · sesión #
                          {session.sessionIndex + 1} · {session.periods} per.
                        </span>
                      </span>
                    </span>
                    <Button
                      variant="soft"
                      size="xs"
                      onClick={() =>
                        placeSession(
                          {
                            groupId: session.groupId,
                            sessionIndex: session.sessionIndex,
                          },
                          defaultDay,
                          defaultStart,
                        )
                      }
                    >
                      Ubicar
                    </Button>
                  </div>
                );
              })}
            </div>
          </>
        )}
      </aside>
    </div>
  );
}
