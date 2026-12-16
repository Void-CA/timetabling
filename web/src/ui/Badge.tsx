import type { HTMLAttributes } from "react";
import { cx } from "./cx";

export type BadgeTone = "neutral" | "success" | "warning" | "danger" | "brand";

const TONES: Record<BadgeTone, string> = {
  neutral: "border-line bg-surface-soft text-ink-muted",
  success: "border-success-line bg-success-bg text-brand-800",
  warning: "border-warning-line bg-warning-bg text-warning",
  danger: "border-danger-line bg-danger-bg text-danger",
  brand: "border-brand-200 bg-brand-50 text-brand-800",
};

const BASE =
  "inline-flex items-center gap-1.5 rounded-full border px-2.5 py-0.5 text-[11px] font-semibold leading-5";

export function badgeClass(tone: BadgeTone = "neutral", className?: string): string {
  return cx(BASE, TONES[tone], className);
}

interface BadgeProps extends HTMLAttributes<HTMLSpanElement> {
  tone?: BadgeTone;
}

export function Badge({ tone = "neutral", className, ...props }: BadgeProps) {
  return <span className={badgeClass(tone, className)} {...props} />;
}
