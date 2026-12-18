import { useEffect, useState } from "react";
import { Plus, Trash2 } from "lucide-react";
import type { SessionLayoutRuleDto, SessionPolicyDto } from "../../../workspace/types";
import { Button } from "../../../ui/Button";
import {
  Field,
  checkboxLabelClass,
  compactInputClass,
  inputClass,
} from "../../../ui/Field";

interface SessionPolicyEditorProps {
  policy: SessionPolicyDto;
  onChange: (policy: SessionPolicyDto) => void;
}

function splitLayout(weeklyPeriods: number, maxSessionPeriods: number): number[] {
  const max = Math.max(maxSessionPeriods, 1);
  const parts: number[] = [];
  let remaining = Math.max(weeklyPeriods, 1);
  while (remaining > 0) {
    const piece = Math.min(remaining, max);
    parts.push(piece);
    remaining -= piece;
  }
  return parts;
}

export function SessionPolicyEditor({ policy, onChange }: SessionPolicyEditorProps) {
  const updateRule = (index: number, patch: Partial<SessionLayoutRuleDto>) => {
    onChange({
      ...policy,
      layoutRules: policy.layoutRules.map((rule, current) =>
        current === index ? { ...rule, ...patch } : rule,
      ),
    });
  };

  const addRule = () => {
    const nextLoad = Math.max(0, ...policy.layoutRules.map((rule) => rule.weeklyPeriods)) + 1;
    onChange({
      ...policy,
      layoutRules: [
        ...policy.layoutRules,
        {
          weeklyPeriods: nextLoad,
          layout: splitLayout(nextLoad, policy.maxSessionPeriods),
        },
      ],
    });
  };

  return (
    <div className="grid gap-3">
      <div className="grid gap-1">
        <h3 className="text-sm font-semibold tracking-tight text-ink">Política de sesiones</h3>
        <p className="text-xs leading-relaxed text-ink-muted">
          Deriva las sesiones de cada carga semanal y define las reglas de ubicación. Podés cambiarla
          para otra institución sin tocar el código.
        </p>
      </div>

      <div className="grid gap-2">
        <div className="flex items-center justify-between gap-2">
          <span className="text-[11px] font-semibold uppercase tracking-[0.12em] text-ink-faint">
            Cargas y sesiones
          </span>
          <Button variant="soft" size="xs" onClick={addRule}>
            <Plus className="size-3" aria-hidden="true" />
            Regla
          </Button>
        </div>
        <div className="grid gap-1.5">
          {policy.layoutRules.map((rule, index) => (
            <div className="flex items-center gap-2" key={index}>
              <input
                className={`${compactInputClass} w-14 shrink-0 text-center`}
                type="number"
                min={1}
                aria-label="Períodos semanales"
                value={rule.weeklyPeriods}
                onChange={(event) =>
                  updateRule(index, { weeklyPeriods: Number(event.target.value) })
                }
              />
              <span className="text-[11px] text-ink-faint">→</span>
              <NumberListInput
                value={rule.layout}
                ariaLabel="Layout de sesiones"
                className={`${compactInputClass} min-w-0 flex-1`}
                onChange={(layout) => updateRule(index, { layout })}
              />
              <Button
                variant="ghostDanger"
                size="iconSm"
                aria-label="Quitar regla de layout"
                onClick={() =>
                  onChange({
                    ...policy,
                    layoutRules: policy.layoutRules.filter(
                      (_, current) => current !== index,
                    ),
                  })
                }
              >
                <Trash2 className="size-3.5" aria-hidden="true" />
              </Button>
            </div>
          ))}
        </div>
      </div>

      <div className="grid grid-cols-2 gap-3">
        <Field label="Máx. períodos por sesión">
          <input
            className={inputClass}
            type="number"
            min={1}
            value={policy.maxSessionPeriods}
            onChange={(event) =>
              onChange({ ...policy, maxSessionPeriods: Number(event.target.value) })
            }
          />
        </Field>
        <Field label="Inicios alineados a pausas">
          <NumberListInput
            value={policy.alignedStartPeriods}
            ariaLabel="Sesiones que requieren inicio alineado"
            onChange={(alignedStartPeriods) =>
              onChange({ ...policy, alignedStartPeriods })
            }
            className={inputClass}
            placeholder="ej. 2 (vacío = sin regla)"
          />
        </Field>
      </div>

      <Field label="Días distintos si la carga supera (vacío = desactivado)">
        <input
          className={inputClass}
          type="number"
          min={1}
          placeholder="desactivado"
          value={policy.distinctDaysThreshold ?? ""}
          onChange={(event) =>
            onChange({
              ...policy,
              distinctDaysThreshold:
                event.target.value === "" ? null : Number(event.target.value),
            })
          }
        />
      </Field>

      <div className="grid gap-2">
        <label className={checkboxLabelClass}>
          <input
            className="mt-0.5 size-3.5"
            type="checkbox"
            checked={policy.allowBreakCrossing}
            onChange={(event) =>
              onChange({ ...policy, allowBreakCrossing: event.target.checked })
            }
          />
          Permitir que una sesión cruce descansos cortos
        </label>
        <label className={checkboxLabelClass}>
          <input
            className="mt-0.5 size-3.5"
            type="checkbox"
            checked={policy.allowEatingBreakCrossing}
            onChange={(event) =>
              onChange({ ...policy, allowEatingBreakCrossing: event.target.checked })
            }
          />
          Permitir que una sesión cruce el almuerzo
        </label>
      </div>
    </div>
  );
}

function NumberListInput({
  value,
  onChange,
  ariaLabel,
  className = compactInputClass,
  placeholder,
}: {
  value: number[];
  onChange: (value: number[]) => void;
  ariaLabel: string;
  className?: string;
  placeholder?: string;
}) {
  const [text, setText] = useState(value.join(", "));

  useEffect(() => {
    setText(value.join(", "));
  }, [value]);

  const commit = () => {
    const trimmed = text.trim();
    if (!trimmed) {
      onChange([]);
      return;
    }
    const parts = trimmed
      .split(/[\s,]+/)
      .filter(Boolean)
      .map(Number);
    if (parts.length > 0 && parts.every((part) => Number.isInteger(part) && part >= 1)) {
      onChange(parts);
    } else {
      setText(value.join(", "));
    }
  };

  return (
    <input
      className={className}
      aria-label={ariaLabel}
      placeholder={placeholder}
      value={text}
      onChange={(event) => setText(event.target.value)}
      onBlur={commit}
      onKeyDown={(event) => {
        if (event.key === "Enter") {
          event.preventDefault();
          commit();
        }
      }}
    />
  );
}
