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
    <div className="subnav" role="tablist" aria-label={label}>
      {items.map((item) => (
        <button
          key={item.id}
          type="button"
          role="tab"
          aria-selected={item.id === active}
          className={item.id === active ? "subnav-button active" : "subnav-button"}
          onClick={() => onChange(item.id)}
        >
          {item.label}
        </button>
      ))}
    </div>
  );
}
