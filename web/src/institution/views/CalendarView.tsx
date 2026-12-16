import { useEffect, useState } from "react";
import { DerivedGridPanel } from "../components/calendar/DerivedGridPanel";
import { PatternChips } from "../components/calendar/PatternChips";
import { PatternEditor } from "../components/calendar/PatternEditor";
import { ReservationsEditor } from "../components/calendar/ReservationsEditor";
import { WEEKDAYS } from "../lib";
import type {
  DayPatternDto,
  ReservedWindowDto,
  Weekday,
} from "../types";
import { useWorkspace } from "../WorkspaceContext";

export function CalendarView() {
  const { workspace, updateCalendar } = useWorkspace();
  const [selectedPattern, setSelectedPattern] = useState("");
  const [selectedDay, setSelectedDay] = useState<Weekday>("Monday");

  const calendar = workspace?.parameters.institution.calendar ?? null;

  useEffect(() => {
    if (!calendar) return;
    const names = Object.keys(calendar.patterns);
    if (names.length === 0) {
      if (selectedPattern !== "") setSelectedPattern("");
      return;
    }
    if (!selectedPattern || !calendar.patterns[selectedPattern]) {
      const dayPattern = calendar.week[selectedDay];
      const fallback =
        dayPattern && calendar.patterns[dayPattern] ? dayPattern : names[0];
      if (fallback !== selectedPattern) setSelectedPattern(fallback);
    }
  }, [calendar, selectedPattern, selectedDay]);

  if (!workspace || !calendar) return null;

  const temporal = workspace.results.temporal;
  const patternNames = Object.keys(calendar.patterns);
  const activeDays = WEEKDAYS.filter((day) => calendar.week[day.value] !== undefined);

  const pattern = calendar.patterns[selectedPattern] ?? null;
  const preview = temporal.patterns[selectedPattern] ?? null;
  const dayPattern = calendar.week[selectedDay];
  const patternAssignedToDay = dayPattern === selectedPattern;
  const previewReserved = patternAssignedToDay
    ? calendar.reserved.filter((window) => window.weekday === selectedDay)
    : [];

  const assignedDays = WEEKDAYS.filter(
    (day) => calendar.week[day.value] === selectedPattern,
  ).map((day) => day.value);

  const selectDay = (weekday: Weekday) => {
    setSelectedDay(weekday);
    const assigned = calendar.week[weekday];
    if (assigned && calendar.patterns[assigned]) {
      setSelectedPattern(assigned);
    }
  };

  const selectPattern = (name: string) => {
    setSelectedPattern(name);
    const matchingDay = WEEKDAYS.find(
      (day) => calendar.week[day.value] === name,
    );
    if (matchingDay) {
      setSelectedDay(matchingDay.value);
    }
  };

  const addPattern = () => {
    let index = patternNames.length + 1;
    while (calendar.patterns[`patron-${index}`]) index += 1;
    const name = `patron-${index}`;
    const base: DayPatternDto = pattern
      ? structuredClone(pattern)
      : {
          start: "08:00",
          end: "16:40",
          periodMinutes: 50,
          groupSize: 2,
          lunchPolicy: "optional",
          pauses: [],
        };
    updateCalendar({
      ...calendar,
      patterns: { ...calendar.patterns, [name]: base },
    });
    setSelectedPattern(name);
  };

  const updatePattern = (next: DayPatternDto) => {
    if (!selectedPattern) return;
    updateCalendar({
      ...calendar,
      patterns: { ...calendar.patterns, [selectedPattern]: next },
    });
  };

  const toggleDay = (weekday: Weekday) => {
    if (!selectedPattern) return;
    const week = { ...calendar.week };
    if (week[weekday] === selectedPattern) {
      delete week[weekday];
    } else {
      week[weekday] = selectedPattern;
    }
    updateCalendar({ ...calendar, week });
    setSelectedDay(weekday);
  };

  const deletePattern = () => {
    if (!selectedPattern || assignedDays.length > 0 || patternNames.length <= 1) return;
    const patterns = { ...calendar.patterns };
    delete patterns[selectedPattern];
    const nextName = Object.keys(patterns)[0] ?? "";
    updateCalendar({ ...calendar, patterns });
    setSelectedPattern(nextName);
  };

  const updateReserved = (reserved: ReservedWindowDto[]) => {
    updateCalendar({ ...calendar, reserved });
  };

  let notice: string | null = null;
  if (dayPattern === undefined) {
    notice = "Día libre";
  } else if (!patternAssignedToDay) {
    notice = "Patrón distinto al del día";
  }

  return (
    <section className="page-section">
      <div className="page-heading">
        <div>
          <p className="eyebrow">01 · Capa temporal</p>
          <h2>Calendario</h2>
          <p className="muted">
            Configurá el patrón temporal, sus días de aplicación y las reservas; la
            grilla derivada se actualiza con esa configuración.
          </p>
        </div>
      </div>

      <div className="calendar-workbench">
        <aside className="panel calendar-config">
          <section className="config-block">
            <div className="config-heading">
              <h3>Plantilla temporal</h3>
              <span className="muted">{patternNames.length} patrones</span>
            </div>
            <PatternChips
              names={patternNames}
              selected={selectedPattern}
              onSelect={selectPattern}
              onAdd={addPattern}
            />
            {pattern ? (
              <PatternEditor
                name={selectedPattern}
                pattern={pattern}
                assignedDays={assignedDays}
                canDelete={assignedDays.length === 0 && patternNames.length > 1}
                onChange={updatePattern}
                onToggleDay={toggleDay}
                onDelete={deletePattern}
              />
            ) : (
              <p className="muted">No hay patrones configurados.</p>
            )}
          </section>

          <section className="config-block">
            <ReservationsEditor
              weekday={selectedDay}
              reserved={calendar.reserved}
              onChange={updateReserved}
            />
          </section>
        </aside>

        <section className="panel calendar-result">
          <div className="day-strip" role="tablist" aria-label="Día de la semana">
            {WEEKDAYS.map((day) => {
              const assigned = calendar.week[day.value];
              const reservedCount = calendar.reserved.filter(
                (window) => window.weekday === day.value,
              ).length;
              return (
                <button
                  key={day.value}
                  type="button"
                  role="tab"
                  aria-selected={day.value === selectedDay}
                  className={
                    day.value === selectedDay ? "day-strip-button active" : "day-strip-button"
                  }
                  onClick={() => selectDay(day.value)}
                >
                  <strong>{day.label}</strong>
                  <span>{assigned ?? "libre"}</span>
                  {reservedCount > 0 ? (
                    <em>
                      {reservedCount} reserva{reservedCount === 1 ? "" : "s"}
                    </em>
                  ) : null}
                </button>
              );
            })}
          </div>

          {preview ? (
            <DerivedGridPanel
              weekday={selectedDay}
              patternName={selectedPattern}
              preview={preview}
              reserved={previewReserved}
              notice={notice}
            />
          ) : (
            <div className="empty-state">Sin patrón para previsualizar.</div>
          )}
        </section>
      </div>
    </section>
  );
}
