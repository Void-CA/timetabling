import { Check, X } from "lucide-react";
import { WEEKDAYS } from "../../../workspace/format";
import type { Weekday } from "../../../workspace/types";
import { cx } from "../../../ui/cx";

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
    <div className="flex flex-wrap gap-1.5">
      {WEEKDAYS.map((day) => {
        const isExcluded = excluded.includes(day.value);
        return (
          <button
            key={day.value}
            type="button"
            aria-pressed={isExcluded}
            aria-label={`${day.label}: ${isExcluded ? "excluido" : "activo"}`}
            className={cx(
              "inline-flex h-8 cursor-pointer items-center gap-1 rounded-lg border px-2.5 text-xs font-semibold transition-colors",
              isExcluded
                ? "border-warning-line bg-warning-bg text-warning hover:border-warning"
                : "border-brand-200 bg-brand-50 text-brand-800 hover:border-brand-600",
            )}
            onClick={() => toggle(day.value)}
            title={
              isExcluded
                ? "Día excluido: clic para activarlo"
                : "Día activo: clic para excluirlo"
            }
          >
            {isExcluded ? (
              <X className="size-3.5" aria-hidden="true" />
            ) : (
              <Check className="size-3.5" aria-hidden="true" />
            )}
            {SHORT_LABELS[day.value]}
          </button>
        );
      })}
    </div>
  );
}
