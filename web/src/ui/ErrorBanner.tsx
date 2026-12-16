import type { ReactNode } from "react";

export function ErrorBanner({ children }: { children: ReactNode }) {
  return (
    <div
      role="alert"
      className="rounded-xl border border-danger-line bg-danger-bg px-4 py-3 text-sm text-danger"
    >
      {children}
    </div>
  );
}
