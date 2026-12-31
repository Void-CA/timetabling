import { ArrowRight } from "lucide-react";
import { findGroupIdInMessage, humanizeMessage, groupLabel } from "../workspace/format";
import type { InstitutionDto, ValidationDto } from "../workspace/types";
import { Badge } from "../ui/Badge";

interface ValidationPanelProps {
  validation: ValidationDto;
  institution?: InstitutionDto;
  onFocusGroup?: (groupId: string) => void;
}

export function ValidationPanel({ validation, institution, onFocusGroup }: ValidationPanelProps) {
  return (
    <div className="grid gap-4">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <h3 className="text-base font-semibold tracking-tight text-ink">Validación</h3>
        <Badge tone={validation.valid ? "success" : "danger"}>
          {validation.valid ? "Válida" : "Inválida"}
        </Badge>
      </div>

      {validation.valid ? (
        <p className="text-sm text-ink-muted">
          Sin errores de datos, conflictos ni sesiones sin ubicar.
        </p>
      ) : null}

      {validation.modelErrors.length > 0 ? (
        <IssueList
          title="Errores de datos"
          items={validation.modelErrors}
          institution={institution}
          onFocusGroup={onFocusGroup}
        />
      ) : null}

      {validation.violations.length > 0 ? (
        <IssueList
          title="Conflictos de la oferta"
          items={validation.violations}
          institution={institution}
          onFocusGroup={onFocusGroup}
        />
      ) : null}

      {validation.unplaced.length > 0 ? (
        <section className="grid gap-2">
          <h4 className="text-sm font-semibold text-ink">
            Sesiones sin ubicar ({validation.unplaced.length})
          </h4>
          <ul className="m-0 grid list-disc gap-1.5 pl-5 text-[13px] text-ink-muted marker:text-ink-faint">
            {validation.unplaced.map((unplaced) => (
              <li
                key={`${unplaced.groupId}-${unplaced.sessionIndex}`}
                className="flex flex-wrap items-center justify-between gap-2"
              >
                <span>
                  {institution
                    ? groupLabel(institution, unplaced.groupId)
                    : unplaced.groupId}{" "}
                  · sesión #{unplaced.sessionIndex + 1} ({unplaced.periods} períodos)
                </span>
                {onFocusGroup ? (
                  <button
                    type="button"
                    className="inline-flex cursor-pointer items-center gap-1 text-xs font-semibold text-brand-700 hover:text-brand-900"
                    onClick={() => onFocusGroup(unplaced.groupId)}
                  >
                    Ir al grupo
                    <ArrowRight className="size-3.5" aria-hidden="true" />
                  </button>
                ) : null}
              </li>
            ))}
          </ul>
        </section>
      ) : null}
    </div>
  );
}

function IssueList({
  title,
  items,
  institution,
  onFocusGroup,
}: {
  title: string;
  items: string[];
  institution?: InstitutionDto;
  onFocusGroup?: (groupId: string) => void;
}) {
  return (
    <section className="grid gap-2">
      <h4 className="text-sm font-semibold text-ink">
        {title} ({items.length})
      </h4>
      <ul className="m-0 grid list-disc gap-1.5 pl-5 text-[13px] text-ink-muted marker:text-ink-faint">
        {items.map((item, index) => {
          const groupId =
            institution && onFocusGroup
              ? findGroupIdInMessage(institution, item)
              : null;
          return (
            <li key={index} className="flex flex-wrap items-center gap-x-2 gap-y-1">
              <span>{institution ? humanizeMessage(institution, item) : item}</span>
              {groupId && onFocusGroup ? (
                <button
                  type="button"
                  className="inline-flex cursor-pointer items-center gap-1 text-xs font-semibold text-brand-700 hover:text-brand-900"
                  onClick={() => onFocusGroup(groupId)}
                >
                  Ir al grupo
                  <ArrowRight className="size-3.5" aria-hidden="true" />
                </button>
              ) : null}
            </li>
          );
        })}
      </ul>
    </section>
  );
}
