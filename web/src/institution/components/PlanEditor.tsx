import { WEEKDAYS, sectionLabel, sectionLayout, subjectName } from "../lib";
import type {
  InstitutionDto,
  SessionAssignmentDto,
  WeeklyPlanDto,
} from "../types";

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
    const layout = sectionLayout(section);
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
    const weekday = (Object.keys(institution.calendar.week)[0] as SessionAssignmentDto["weekday"]) ?? "Monday";
    const start = institution.calendar.patterns[
      institution.calendar.week[weekday] ?? ""
    ]?.start ?? "08:00";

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
      ({ assignment }) => !requiredKeys.has(`${assignment.sectionId}#${assignment.sessionIndex}`),
    );

  return (
    <div className="editor-stack">
      {required.length === 0 ? (
        <p className="muted">Agregá secciones para definir sesiones.</p>
      ) : (
        <div className="plan-list">
          {required.map((session) => {
            const index = findAssignment(session.sectionId, session.sessionIndex);
            const assignment = index >= 0 ? plan.assignments[index] : null;
            const section = institution.sections.find(
              (item) => item.id === session.sectionId,
            );

            return (
              <div className="plan-row" key={`${session.sectionId}#${session.sessionIndex}`}>
                <div className="plan-session-info">
                  <strong>{subjectName(institution, session.subjectId)}</strong>
                  <span>
                    {sectionLabel(institution, session.sectionId)} · sesión #
                    {session.sessionIndex + 1} · {session.periods} período
                    {session.periods === 1 ? "" : "s"}
                  </span>
                </div>

                {assignment ? (
                  <>
                    <select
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
                    <input
                      type="time"
                      value={assignment.start}
                      onChange={(event) => updateAssignment(index, { start: event.target.value })}
                    />
                    <select
                      value={assignment.spaceId}
                      onChange={(event) => updateAssignment(index, { spaceId: event.target.value })}
                    >
                      {institution.spaces.map((space) => (
                        <option key={space.id} value={space.id}>
                          {space.name}
                        </option>
                      ))}
                    </select>
                    <select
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
                    <button
                      type="button"
                      className="icon-button"
                      aria-label="Quitar ubicación"
                      onClick={() => removeAssignment(session.sectionId, session.sessionIndex)}
                    >
                      ×
                    </button>
                  </>
                ) : (
                  <div className="unplaced-row">
                    <span className="badge warning">Sin ubicar</span>
                    <button
                      type="button"
                      className="ghost-button small"
                      onClick={() => placeAssignment(session)}
                    >
                      Ubicar
                    </button>
                  </div>
                )}
              </div>
            );
          })}
        </div>
      )}

      {extraAssignments.length > 0 ? (
        <section className="editor-block">
          <div className="inline-heading">
            <h4>Asignaciones huérfanas</h4>
          </div>
          <p className="muted">
            Estas asignaciones ya no corresponden a ninguna sesión requerida.
          </p>
          {extraAssignments.map(({ assignment, index }) => (
            <div className="plan-row orphan" key={index}>
              <span>
                {sectionLabel(institution, assignment.sectionId)} · sesión #
                {assignment.sessionIndex + 1} · {assignment.weekday} {assignment.start}
              </span>
              <button
                type="button"
                className="icon-button"
                aria-label="Eliminar asignación huérfana"
                onClick={() =>
                  onChange({
                    assignments: plan.assignments.filter((_, current) => current !== index),
                  })
                }
              >
                ×
              </button>
            </div>
          ))}
        </section>
      ) : null}
    </div>
  );
}
