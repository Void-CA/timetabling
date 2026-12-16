import { Plus } from "lucide-react";
import { useEffect, useState, type ReactNode } from "react";
import { Button } from "../../ui/Button";
import { cx } from "../../ui/cx";

interface MasterDetailProps<T> {
  items: T[];
  onChange: (items: T[]) => void;
  getId: (item: T) => string;
  getTitle: (item: T, index: number) => ReactNode;
  getMeta?: (item: T, index: number) => ReactNode;
  createItem: () => T;
  addLabel: string;
  renderDetail: (
    item: T,
    index: number,
    update: (patch: Partial<T>) => void,
    remove: () => void,
  ) => ReactNode;
  emptyListText?: string;
}

export function MasterDetail<T>({
  items,
  onChange,
  getId,
  getTitle,
  getMeta,
  createItem,
  addLabel,
  renderDetail,
  emptyListText = "Todavía no hay elementos.",
}: MasterDetailProps<T>) {
  const [selectedId, setSelectedId] = useState<string | null>(null);

  useEffect(() => {
    if (items.length === 0) {
      if (selectedId !== null) setSelectedId(null);
      return;
    }
    if (!selectedId || !items.some((item) => getId(item) === selectedId)) {
      setSelectedId(getId(items[0]));
    }
  }, [items, selectedId, getId]);

  const selectedIndex = items.findIndex((item) => getId(item) === selectedId);
  const selected = selectedIndex >= 0 ? items[selectedIndex] : null;

  const add = () => {
    const item = createItem();
    onChange([...items, item]);
    setSelectedId(getId(item));
  };

  const updateSelected = (patch: Partial<T>) => {
    if (selectedIndex < 0) return;
    onChange(items.map((item, index) => (index === selectedIndex ? { ...item, ...patch } : item)));
  };

  const removeSelected = () => {
    if (selectedIndex < 0) return;
    onChange(items.filter((_, index) => index !== selectedIndex));
  };

  return (
    <div className="grid items-start gap-5 md:grid-cols-[minmax(210px,250px)_minmax(0,1fr)] md:gap-6">
      <aside className="grid min-w-0 content-start gap-3">
        <Button variant="soft" size="sm" className="w-full" onClick={add}>
          <Plus className="size-3.5" aria-hidden="true" />
          {addLabel}
        </Button>

        {items.length === 0 ? (
          <p className="px-1 text-xs text-ink-faint">{emptyListText}</p>
        ) : (
          <div className="grid max-h-[560px] gap-1 overflow-y-auto pr-1">
            {items.map((item, index) => {
              const id = getId(item);
              const active = id === selectedId;
              return (
                <button
                  key={id}
                  type="button"
                  className={cx(
                    "grid w-full cursor-pointer gap-0.5 rounded-lg border px-3 py-2 text-left text-[13px] transition-colors",
                    active
                      ? "border-brand-600 bg-brand-50 shadow-sm"
                      : "border-transparent text-ink-muted hover:border-line hover:bg-surface-soft",
                  )}
                  onClick={() => setSelectedId(id)}
                >
                  <strong
                    className={cx(
                      "truncate text-[13px] font-semibold",
                      active ? "text-brand-800" : "text-ink",
                    )}
                  >
                    {getTitle(item, index)}
                  </strong>
                  {getMeta ? (
                    <span
                      className={cx(
                        "truncate text-xs",
                        active ? "text-brand-700" : "text-ink-faint",
                      )}
                    >
                      {getMeta(item, index)}
                    </span>
                  ) : null}
                </button>
              );
            })}
          </div>
        )}
      </aside>

      <div className="min-w-0 border-t border-line pt-4 md:border-l md:border-t-0 md:pl-6 md:pt-0">
        {selected ? (
          renderDetail(selected, selectedIndex, updateSelected, removeSelected)
        ) : (
          <p className="text-sm text-ink-faint">Seleccioná un elemento o agregá uno nuevo.</p>
        )}
      </div>
    </div>
  );
}
