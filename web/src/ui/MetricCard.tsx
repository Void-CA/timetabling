import type { ReactNode } from "react";

interface MetricCardProps {
  label: ReactNode;
  value: ReactNode;
}

export function MetricCard({ label, value }: MetricCardProps) {
  return (
    <article className="grid content-start gap-1.5 rounded-xl border border-line bg-surface-soft px-4 py-3">
      <span className="text-[11px] font-semibold uppercase tracking-[0.08em] text-ink-faint">
        {label}
      </span>
      <strong className="text-lg font-semibold tracking-tight text-ink tabular-nums">
        {value}
      </strong>
    </article>
  );
}
