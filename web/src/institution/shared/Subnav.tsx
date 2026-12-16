import { cx } from "../../ui/cx";

export interface SubnavItem<T extends string> {
  id: T;
  label: string;
}

interface SubnavProps<T extends string> {
  items: SubnavItem<T>[];
  active: T;
  onChange: (id: T) => void;
  label: string;
}

export function Subnav<T extends string>({ items, active, onChange, label }: SubnavProps<T>) {
  return (
    <div
      className="inline-flex w-fit max-w-full flex-wrap items-center gap-1 rounded-xl border border-line bg-surface p-1 shadow-card"
      role="tablist"
      aria-label={label}
    >
      {items.map((item) => (
        <button
          key={item.id}
          type="button"
          role="tab"
          aria-selected={item.id === active}
          className={cx(
            "inline-flex h-8 cursor-pointer items-center rounded-lg px-3 text-xs font-semibold transition-colors",
            item.id === active
              ? "bg-brand-700 text-white shadow-sm"
              : "text-ink-muted hover:bg-brand-50 hover:text-brand-800",
          )}
          onClick={() => onChange(item.id)}
        >
          {item.label}
        </button>
      ))}
    </div>
  );
}
