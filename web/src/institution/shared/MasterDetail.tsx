import { useEffect, useState, type ReactNode } from "react";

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
    <div className="master-detail">
      <aside className="master-pane">
        <div className="master-toolbar">
          <button type="button" className="add-button" onClick={add}>
            + {addLabel}
          </button>
        </div>

        {items.length === 0 ? (
          <p className="muted master-empty">{emptyListText}</p>
        ) : (
          <div className="master-list">
            {items.map((item, index) => {
              const id = getId(item);
              const active = id === selectedId;
              return (
                <button
                  key={id}
                  type="button"
                  className={active ? "master-item active" : "master-item"}
                  onClick={() => setSelectedId(id)}
                >
                  <strong>{getTitle(item, index)}</strong>
                  {getMeta ? <span>{getMeta(item, index)}</span> : null}
                </button>
              );
            })}
          </div>
        )}
      </aside>

      <div className="detail-pane">
        {selected ? (
          renderDetail(selected, selectedIndex, updateSelected, removeSelected)
        ) : (
          <p className="muted">Seleccioná un elemento o agregá uno nuevo.</p>
        )}
      </div>
    </div>
  );
}
