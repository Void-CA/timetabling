import { MapPin, X } from "lucide-react";
import { WEEKDAYS, sectionLabel, sectionLayout, subjectName } from "../../../workspace/format";
import type { InstitutionDto, SessionAssignmentDto, WeeklyPlanDto } from "../../../workspace/types";
import { Badge } from "../../../ui/Badge";
import { Button } from "../../../ui/Button";
import {
  compactSelectClass,
  compactTimeClass,
} from "../../../ui/Field";

interface PlanEditorProps {
  institution: InstitutionDto;
  plan: WeeklyPlanDto;
  onChange: (plan: WeeklyPlanDto) => void;
}

interface RequiredSession {
  sectionId: string;
  subjectId: string;
  sessionIndex: number;
  periods: number;
}

export function PlanEditor({ institution, plan, onChange }: PlanEditorProps) {
  const required: RequiredSession[] = institution.sections.flatMap((section) => {
    const layout = sectionLayout(section, institution);
    if (!layout) return [];
    return layout.map((periods, sessionIndex) => ({
      sectionId: section.id,
      subjectId: section.subjectId,
      sessionIndex,
      periods,
    }));
  });

  const findAssignment = (sectionId: string, sessionIndex: number) =>
    plan.assignments.findIndex(
      (assignment) =>
        assignment.sectionId === sectionId && assignment.sessionIndex === sessionIndex,
    );

  const updateAssignment = (index: number, patch: Partial<SessionAssignmentDto>) => {
    onChange({
      assignments: plan.assignments.map((assignment, current) =>
        current === index ? { ...assignment, ...patch } : assignment,
      ),
    });
  };

  const removeAssignment = (sectionId: string, sessionIndex: number) => {
    onChange({
      assignments: plan.assignments.filter(
        (assignment) =>
          !(assignment.sectionId === sectionId && assignment.sessionIndex === sessionIndex),
      ),
    });
  };

  const placeAssignment = (session: RequiredSession) => {
    const section = institution.sections.find((item) => item.id === session.sectionId);
    const weekday =
      WEEKDAYS.find((day) => !institution.calendar.excludedWeekdays.includes(day.value))
        ?.value ?? "Monday";
    const start = institution.calendar.pattern.start;

    onChange({
      assignments: [
        ...plan.assignments,
        {
          sectionId: session.sectionId,
          sessionIndex: session.sessionIndex,
          weekday,
          start,
          spaceId: institution.spaces[0]?.id ?? "",
          teacherId: section?.teacherId ?? institution.teachers[0]?.id ?? "",
        },
      ],
    });
  };

  const requiredKeys = new Set(
    required.map((session) => `${session.sectionId}#${session.sessionIndex}`),
  );
  const extraAssignments = plan.assignments
    .map((assignment, index) => ({ assignment, index }))
    .filter(
      ({ assignment }) =>
        !requiredKeys.has(`${assignment.sectionId}#${assignment.sessionIndex}`),
    );

  return (
    <div className="grid gap-4">
      {required.length === 0 ? (
        <p className="text-sm text-ink-faint">Agregá secciones para definir sesiones.</p>
      ) : (
        <div className="grid gap-2">
          {required.map((session) => {
            const index = findAssignment(session.sectionId, session.sessionIndex);
            const assignment = index >= 0 ? plan.assignments[index] : null;
            const section = institution.sections.find(
              (item) => item.id === session.sectionId,
            );

            return (
              <div
                className="flex flex-wrap items-center gap-2 rounded-xl border border-line bg-surface-soft p-3"
                key={`${session.sectionId}#${session.sessionIndex}`}
              >
                <div className="grid min-w-[170px] flex-1 basis-52 gap-0.5 text-xs text-ink-muted">
                  <strong className="text-[13px] font-semibold text-ink">
                    {subjectName(institution, session.subjectId)}
                  </strong>
                  <span className="text-[11px] text-ink-faint">
                    {sectionLabel(institution, session.sectionId)} · sesión #
                    {session.sessionIndex + 1} · {session.periods} período
                    {session.periods === 1 ? "" : "s"}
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
                            weekday: event.target.value as SessionAssignmentDto["weekday"],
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
                      onClick={() =>
                        removeAssignment(session.sectionId, session.sessionIndex)
                      }
                    >
                      <X className="size-3.5" aria-hidden="true" />
                    </Button>
                  </>
                ) : (
                  <div className="flex flex-1 basis-full flex-wrap items-center justify-end gap-2 sm:basis-auto">
                    <Badge tone="warning">Sin ubicar</Badge>
                    <Button variant="soft" size="sm" onClick={() => placeAssignment(session)}>
                      <MapPin className="size-3.5" aria-hidden="true" />
                      Ubicar
                    </Button>
                  </div>
                )}
              </div>
            );
          })}
        </div>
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
                {sectionLabel(institution, assignment.sectionId)} · sesión #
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
