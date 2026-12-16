import {
  WEEKDAYS,
  sectionLabel,
  spaceName,
  subjectName,
  teacherName,
} from "../lib";
import type {
  CalendarDto,
  InstitutionDto,
  ScheduleEntryDto,
} from "../types";

interface WeeklyBoardProps {
  institution: InstitutionDto;
  calendar: CalendarDto;
  schedule: ScheduleEntryDto[];
}

export function WeeklyBoard({ institution, calendar, schedule }: WeeklyBoardProps) {
  const activeDays = WEEKDAYS.filter((day) => calendar.week[day.value]);
  const days = activeDays.length > 0 ? activeDays : WEEKDAYS.slice(0, 5);

  return (
    <div className="week-board-scroll">
      <div
        className="week-board"
        style={{ gridTemplateColumns: `repeat(${days.length}, minmax(160px, 1fr))` }}
      >
        {days.map((day) => {
          const entries = schedule
            .filter((entry) => entry.weekday === day.value)
            .sort((left, right) => left.start.localeCompare(right.start));
          const reserved = calendar.reserved.filter(
            (window) => window.weekday === day.value,
          );

          return (
            <section className="week-column" key={day.value}>
              <header className="week-column-header">
                <strong>{day.label}</strong>
                <span className="muted">{calendar.week[day.value] ?? "libre"}</span>
                {reserved.length > 0 ? (
                  <span className="week-column-reserved">
                    {reserved
                      .map((window) => `Reserva ${window.start}–${window.end}`)
                      .join(" · ")}
                  </span>
                ) : null}
              </header>

              <div className="week-column-body">
                {entries.length === 0 ? (
                  <span className="week-column-empty">Sin sesiones</span>
                ) : (
                  entries.map((entry, index) => (
                    <article
                      key={`${entry.sectionId}-${entry.sessionIndex}-${index}`}
                      className={
                        entry.end ? "session-card" : "session-card invalid"
                      }
                    >
                      <span className="session-time">
                        {entry.start}
                        {entry.end ? `–${entry.end}` : " → ?"}
                      </span>
                      <strong>{subjectName(institution, entry.subjectId)}</strong>
                      <span>{sectionLabel(institution, entry.sectionId)}</span>
                      <span className="session-meta">
                        {teacherName(institution, entry.teacherId)} ·{" "}
                        {spaceName(institution, entry.spaceId)}
                      </span>
                    </article>
                  ))
                )}
              </div>
            </section>
          );
        })}
      </div>
    </div>
  );
}
