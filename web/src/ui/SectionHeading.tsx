import type { ReactNode } from "react";
import { cx } from "./cx";

interface SectionHeadingProps {
  title: ReactNode;
  meta?: ReactNode;
  action?: ReactNode;
  level?: "section" | "subsection";
  className?: string;
}

export function SectionHeading({
  title,
  meta,
  action,
  level = "section",
  className,
}: SectionHeadingProps) {
  const Heading = level === "subsection" ? "h4" : "h3";

  return (
    <div className={cx("flex items-center justify-between gap-3", className)}>
      <Heading
        className={cx(
          "font-semibold leading-5 text-ink",
          level === "subsection" ? "text-[13px]" : "text-sm",
        )}
      >
        {title}
      </Heading>
      {meta || action ? (
        <div className="flex shrink-0 items-center gap-2">
          {meta ? (
            <span className="whitespace-nowrap text-[11px] leading-5 text-ink-faint">
              {meta}
            </span>
          ) : null}
          {action}
        </div>
      ) : null}
    </div>
  );
}
