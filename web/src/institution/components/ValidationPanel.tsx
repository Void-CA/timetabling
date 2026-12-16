import { humanizeMessage, sectionLabel } from "../lib";
import type { InstitutionDto, ValidationDto } from "../types";

interface ValidationPanelProps {
  validation: ValidationDto;
  institution?: InstitutionDto;
}

export function ValidationPanel({ validation, institution }: ValidationPanelProps) {
  return (
    <div className="validation-panel">
      <div className="panel-heading">
        <h3>Validación</h3>
        <span className={validation.valid ? "badge success" : "badge danger"}>
          {validation.valid ? "VÁLIDA" : "INVÁLIDA"}
        </span>
      </div>

      {validation.valid ? (
        <p className="muted">Sin errores de modelo, violaciones ni sesiones sin ubicar.</p>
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
        <section className="issue-list">
          <h4>Sesiones sin ubicar ({validation.unplaced.length})</h4>
          <ul>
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
    <section className="issue-list">
      <h4>
        {title} ({items.length})
      </h4>
      <ul>
        {items.map((item, index) => (
          <li key={index}>{item}</li>
        ))}
      </ul>
    </section>
  );
}
