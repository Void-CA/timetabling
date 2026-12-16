import { WEEKDAYS } from "../../lib";
import type { Weekday } from "../../types";

const SHORT_LABELS: Record<Weekday, string> = {
  Monday: "Lun",
  Tuesday: "Mar",
  Wednesday: "Mié",
  Thursday: "Jue",
  Friday: "Vie",
  Saturday: "Sáb",
  Sunday: "Dom",
};

interface ExcludedDaysEditorProps {
  excluded: Weekday[];
  onChange: (excluded: Weekday[]) => void;
}

export function ExcludedDaysEditor({ excluded, onChange }: ExcludedDaysEditorProps) {
  const toggle = (weekday: Weekday) => {
    const next = excluded.includes(weekday)
      ? excluded.filter((day) => day !== weekday)
      : [...excluded, weekday];
    onChange(WEEKDAYS.map((day) => day.value).filter((day) => next.includes(day)));
  };

  return (
    <div className="day-toggle-list">
      {WEEKDAYS.map((day) => {
        const isExcluded = excluded.includes(day.value);
        return (
          <button
            key={day.value}
            type="button"
            aria-pressed={isExcluded}
            aria-label={`${day.label}: ${isExcluded ? "excluido" : "activo"}`}
            className={isExcluded ? "day-toggle excluded" : "day-toggle active"}
            onClick={() => toggle(day.value)}
            title={
              isExcluded
                ? "Día excluido: clic para activarlo"
                : "Día activo: clic para excluirlo"
            }
          >
            <span aria-hidden="true">{isExcluded ? "×" : "✓"}</span>
            {SHORT_LABELS[day.value]}
          </button>
        );
      })}
    </div>
  );
}
