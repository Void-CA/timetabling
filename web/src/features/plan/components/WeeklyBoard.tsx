import {
  WEEKDAYS,
  sectionLabel,
  spaceName,
  subjectName,
  teacherName,
} from "../../../workspace/format";
import type { CalendarDto, InstitutionDto, ScheduleEntryDto } from "../../../workspace/types";
import { cx } from "../../../ui/cx";

interface WeeklyBoardProps {
  institution: InstitutionDto;
  calendar: CalendarDto;
  schedule: ScheduleEntryDto[];
}

const SESSION_CARD =
  "grid gap-0.5 rounded-lg border border-l-[3px] px-2.5 py-2 text-xs";

export function WeeklyBoard({ institution, calendar, schedule }: WeeklyBoardProps) {
  const days = WEEKDAYS.filter((day) => !calendar.excludedWeekdays.includes(day.value));

  if (days.length === 0) {
    return <p className="text-sm text-ink-faint">No hay días activos en el calendario.</p>;
  }

  return (
    <div className="overflow-x-auto pb-1">
      <div
        className="grid min-w-[720px] gap-3"
        style={{ gridTemplateColumns: `repeat(${days.length}, minmax(160px, 1fr))` }}
      >
        {days.map((day) => {
          const entries = schedule
            .filter((entry) => entry.weekday === day.value)
            .sort((left, right) => left.start.localeCompare(right.start));
          const reserved = calendar.reserved.filter((window) => window.weekday === day.value);

          return (
            <section
              className="grid min-h-[280px] grid-rows-[auto_1fr] overflow-hidden rounded-xl border border-line bg-surface-soft"
              key={day.value}
            >
              <header className="grid gap-1 border-b border-line bg-surface px-3.5 py-3">
                <strong className="text-sm font-semibold text-ink">{day.label}</strong>
                <span className="text-[11px] text-ink-faint">jornada base</span>
                {reserved.length > 0 ? (
                  <span className="text-[11px] font-medium text-warning">
                    {reserved
                      .map((window) => `Reserva ${window.start}–${window.end}`)
                      .join(" · ")}
                  </span>
                ) : null}
              </header>

              <div className="grid content-start gap-2 p-2.5">
                {entries.length === 0 ? (
                  <span className="px-1 py-1 text-xs text-ink-faint">Sin sesiones</span>
                ) : (
                  entries.map((entry, index) => (
                    <article
                      key={`${entry.sectionId}-${entry.sessionIndex}-${index}`}
                      className={cx(
                        SESSION_CARD,
                        entry.end
                          ? "border-line border-l-brand-600 bg-surface text-ink-muted"
                          : "border-danger-line border-l-danger bg-danger-bg/70 text-ink-muted",
                      )}
                    >
                      <span className="text-[11px] font-semibold tabular-nums text-brand-700">
                        {entry.start}
                        {entry.end ? `–${entry.end}` : " → ?"}
                      </span>
                      <strong className="text-[13px] font-semibold leading-snug text-ink">
                        {subjectName(institution, entry.subjectId)}
                      </strong>
                      <span>{sectionLabel(institution, entry.sectionId)}</span>
                      <span className="text-[11px] text-ink-faint">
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
