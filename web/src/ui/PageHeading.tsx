import type { ReactNode } from "react";

interface PageHeadingProps {
  eyebrow: ReactNode;
  title: ReactNode;
  description?: ReactNode;
}

export function PageHeading({ eyebrow, title, description }: PageHeadingProps) {
  return (
    <div className="flex flex-wrap items-start justify-between gap-4">
      <div className="grid max-w-2xl gap-1.5">
        <p className="text-[11px] font-semibold uppercase tracking-[0.18em] text-brand-600">
          {eyebrow}
        </p>
        <h2 className="text-2xl font-semibold tracking-tight text-ink sm:text-[1.75rem] sm:leading-tight">
          {title}
        </h2>
        {description ? (
          <p className="text-sm leading-relaxed text-ink-muted">{description}</p>
        ) : null}
      </div>
    </div>
  );
}
