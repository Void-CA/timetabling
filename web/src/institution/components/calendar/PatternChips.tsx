interface PatternChipsProps {
  names: string[];
  selected: string;
  onSelect: (name: string) => void;
  onAdd: () => void;
}

export function PatternChips({ names, selected, onSelect, onAdd }: PatternChipsProps) {
  return (
    <div className="pattern-chips">
      {names.map((name) => (
        <button
          key={name}
          type="button"
          className={name === selected ? "preset-button active" : "preset-button"}
          onClick={() => onSelect(name)}
        >
          {name}
        </button>
      ))}
      <button type="button" className="add-chip" onClick={onAdd}>
        + Nuevo patrón
      </button>
    </div>
  );
}
