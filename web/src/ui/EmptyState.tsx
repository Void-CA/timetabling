import type { ReactNode } from "react";
import { cx } from "./cx";

interface EmptyStateProps {
  children: ReactNode;
  className?: string;
}

export function EmptyState({ children, className }: EmptyStateProps) {
  return (
    <div
      className={cx(
        "grid min-h-60 place-items-center rounded-xl border border-dashed border-line-strong bg-surface-soft px-4 py-8 text-center text-sm text-ink-faint",
        className,
      )}
    >
      {children}
    </div>
  );
}
