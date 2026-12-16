import { humanizeMessage, sectionLabel } from "../workspace/format";
import type { InstitutionDto, ValidationDto } from "../workspace/types";
import { Badge } from "../ui/Badge";

interface ValidationPanelProps {
  validation: ValidationDto;
  institution?: InstitutionDto;
}

export function ValidationPanel({ validation, institution }: ValidationPanelProps) {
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
          Sin errores de modelo, violaciones ni sesiones sin ubicar.
        </p>
      ) : null}

      {validation.modelErrors.length > 0 ? (
        <IssueList
          title="Errores de modelo"
          items={
            institution
              ? validation.modelErrors.map((message) => humanizeMessage(institution, message))
              : validation.modelErrors
          }
        />
      ) : null}

      {validation.violations.length > 0 ? (
        <IssueList
          title="Violaciones"
          items={
            institution
              ? validation.violations.map((message) => humanizeMessage(institution, message))
              : validation.violations
          }
        />
      ) : null}

      {validation.unplaced.length > 0 ? (
        <section className="grid gap-2">
          <h4 className="text-sm font-semibold text-ink">
            Sesiones sin ubicar ({validation.unplaced.length})
          </h4>
          <ul className="m-0 grid list-disc gap-1.5 pl-5 text-[13px] text-ink-muted marker:text-ink-faint">
            {validation.unplaced.map((unplaced) => (
              <li key={`${unplaced.sectionId}-${unplaced.sessionIndex}`}>
                {institution
                  ? sectionLabel(institution, unplaced.sectionId)
                  : unplaced.sectionId}{" "}
                · sesión #{unplaced.sessionIndex + 1} ({unplaced.periods} períodos)
              </li>
            ))}
          </ul>
        </section>
      ) : null}
    </div>
  );
}

function IssueList({ title, items }: { title: string; items: string[] }) {
  return (
    <section className="grid gap-2">
      <h4 className="text-sm font-semibold text-ink">
        {title} ({items.length})
      </h4>
      <ul className="m-0 grid list-disc gap-1.5 pl-5 text-[13px] text-ink-muted marker:text-ink-faint">
        {items.map((item, index) => (
          <li key={index}>{item}</li>
        ))}
      </ul>
    </section>
  );
}
