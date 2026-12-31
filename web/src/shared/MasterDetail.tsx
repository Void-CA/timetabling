import { Plus, Search } from "lucide-react";
import { useEffect, useState, type ReactNode } from "react";
import { Button } from "../ui/Button";
import { cx } from "../ui/cx";
import { inputClass } from "../ui/Field";

interface MasterDetailProps<T> {
  items: T[];
  onChange: (items: T[]) => void;
  getId: (item: T) => string;
  getTitle: (item: T, index: number) => ReactNode;
  getMeta?: (item: T, index: number) => ReactNode;
  getSearchText?: (item: T, index: number) => string;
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

function nodeText(node: ReactNode): string {
  return typeof node === "string" || typeof node === "number" ? String(node) : "";
}

export function MasterDetail<T>({
  items,
  onChange,
  getId,
  getTitle,
  getMeta,
  getSearchText,
  createItem,
  addLabel,
  renderDetail,
  emptyListText = "Todavía no hay elementos.",
}: MasterDetailProps<T>) {
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [query, setQuery] = useState("");

  useEffect(() => {
    if (items.length === 0) {
      if (selectedId !== null) setSelectedId(null);
      return;
    }
    if (!selectedId || !items.some((item) => getId(item) === selectedId)) {
      setSelectedId(getId(items[0]));
    }
  }, [items, selectedId, getId]);

  const normalizedQuery = query.trim().toLowerCase();
  const visibleItems = items
    .map((item, index) => ({ item, index }))
    .filter(({ item, index }) => {
      if (!normalizedQuery) return true;
      const haystack = getSearchText
        ? getSearchText(item, index)
        : `${nodeText(getTitle(item, index))} ${getMeta ? nodeText(getMeta(item, index)) : ""}`;
      return haystack.toLowerCase().includes(normalizedQuery);
    });

  const selectedIndex = items.findIndex((item) => getId(item) === selectedId);
  const selected = selectedIndex >= 0 ? items[selectedIndex] : null;

  const add = () => {
    const item = createItem();
    setQuery("");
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

        {items.length > 0 ? (
          <div className="relative">
            <Search
              className="pointer-events-none absolute left-2.5 top-1/2 size-3.5 -translate-y-1/2 text-ink-faint"
              aria-hidden="true"
            />
            <input
              className={cx(inputClass, "h-8 pl-8 text-xs")}
              type="search"
              value={query}
              placeholder={`Buscar ${addLabel.toLowerCase()}…`}
              aria-label={`Buscar ${addLabel.toLowerCase()}`}
              onChange={(event) => setQuery(event.target.value)}
            />
          </div>
        ) : null}

        {items.length === 0 ? (
          <p className="px-1 text-xs text-ink-faint">{emptyListText}</p>
        ) : visibleItems.length === 0 ? (
          <p className="px-1 text-xs text-ink-faint">Sin resultados para “{query}”.</p>
        ) : (
          <div className="grid max-h-[560px] gap-1 overflow-y-auto pr-1">
            {visibleItems.map(({ item, index }) => {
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
        {normalizedQuery && visibleItems.length > 0 ? (
          <p className="px-1 text-[11px] text-ink-faint">
            {visibleItems.length} de {items.length}
          </p>
        ) : null}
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
