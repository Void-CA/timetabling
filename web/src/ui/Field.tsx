import type { ReactNode } from "react";
import { cx } from "./cx";

const FIELD_CONTROL =
  "w-full min-w-0 border border-line bg-surface text-ink transition-colors placeholder:text-ink-faint hover:border-line-strong focus:border-brand-600 focus:outline-none focus:ring-2 focus:ring-brand-600/15";

export const inputClass = cx(FIELD_CONTROL, "h-9 rounded-lg px-3 text-sm tabular-nums");
export const selectClass = cx(FIELD_CONTROL, "h-9 cursor-pointer rounded-lg px-3 text-sm");
export const compactInputClass = cx(FIELD_CONTROL, "h-8 rounded-md px-2 text-xs tabular-nums");
export const compactSelectClass = cx(
  FIELD_CONTROL,
  "h-8 cursor-pointer rounded-md px-2 text-xs",
);
export const compactTimeClass = cx(
  FIELD_CONTROL,
  "h-8 rounded-md px-1.5 text-[11px] tabular-nums [&::-webkit-calendar-picker-indicator]:hidden",
);
export const compactNumberClass = cx(
  FIELD_CONTROL,
  "h-8 rounded-md px-1 text-center text-xs tabular-nums",
);

export const fieldGridClass = "grid gap-3 sm:grid-cols-2";

export const checkboxChipClass =
  "inline-flex cursor-pointer items-center gap-1.5 rounded-full border border-line bg-surface px-2.5 py-1 text-xs text-ink-muted transition-colors hover:border-brand-600 hover:text-brand-800 has-checked:border-brand-600 has-checked:bg-brand-50 has-checked:text-brand-800";

export const checkboxLabelClass =
  "flex cursor-pointer items-start gap-2 text-[13px] leading-snug text-ink-muted";

interface FieldProps {
  label: ReactNode;
  children: ReactNode;
  className?: string;
}

export function Field({ label, children, className }: FieldProps) {
  return (
    <label className={cx("flex min-w-0 flex-col gap-1.5 text-xs font-medium text-ink-muted", className)}>
      <span>{label}</span>
      {children}
    </label>
  );
}
