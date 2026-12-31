import { useState } from "react";
import { Plus } from "lucide-react";
import { Button } from "../../../ui/Button";
import { inputClass, selectClass } from "../../../ui/Field";
import type { AreaDto } from "../../../workspace/types";

interface AreaPickerProps {
  areas: AreaDto[];
  value: string;
  onSelect: (areaId: string) => void;
  onCreate: (name: string) => { error: string | null; areaId?: string };
  onCreated?: (areaId: string) => void;
}

export function AreaPicker({ areas, value, onSelect, onCreate, onCreated }: AreaPickerProps) {
  const [creating, setCreating] = useState(false);
  const [name, setName] = useState("");
  const [error, setError] = useState<string | null>(null);

  const submit = () => {
    const result = onCreate(name);
    if (result.error) {
      setError(result.error);
      return;
    }
    setError(null);
    setName("");
    setCreating(false);
    if (result.areaId) onCreated?.(result.areaId);
  };

  return (
    <div className="grid gap-1.5">
      <div className="flex min-w-0 gap-2">
        <select
          className={selectClass}
          value={areas.some((area) => area.id === value) ? value : ""}
          onChange={(event) => onSelect(event.target.value)}
        >
          {areas.length === 0 ? <option value="">Sin áreas</option> : null}
          {areas.some((area) => area.id === value) ? null : (
            <option value="">Elegí un área…</option>
          )}
          {areas.map((area) => (
            <option key={area.id} value={area.id}>
              {area.name}
            </option>
          ))}
        </select>
        <Button
          variant="outline"
          size="sm"
          className="h-9 shrink-0"
          onClick={() => {
            setCreating((current) => !current);
            setError(null);
          }}
          title="Crear un área nueva"
        >
          <Plus className="size-3.5" aria-hidden="true" />
          Área
        </Button>
      </div>
      {creating ? (
        <div className="grid gap-1.5 rounded-lg border border-line bg-surface-soft p-2">
          <div className="flex gap-2">
            <input
              className={inputClass}
              placeholder="Nombre del área nueva"
              value={name}
              autoFocus
              onChange={(event) => setName(event.target.value)}
              onKeyDown={(event) => {
                if (event.key === "Enter") {
                  event.preventDefault();
                  submit();
                }
              }}
            />
            <Button variant="primary" size="sm" className="h-9 shrink-0" onClick={submit}>
              Crear
            </Button>
          </div>
          {error ? <p className="text-[11px] text-danger">{error}</p> : null}
        </div>
      ) : null}
    </div>
  );
}
