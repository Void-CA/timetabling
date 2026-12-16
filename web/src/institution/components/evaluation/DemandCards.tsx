import { percent } from "../../lib";
import type { DemandDto } from "../../types";

export function DemandCards({ demand }: { demand: DemandDto }) {
  return (
    <div className="metrics">
      <article className="metric-card">
        <span className="metric-label">Cobertura</span>
        <strong className="metric-value">{percent(demand.completionRatio)}</strong>
      </article>
      <article className="metric-card">
        <span className="metric-label">Sesiones</span>
        <strong className="metric-value">
          {demand.scheduledSessions}/{demand.requiredSessions}
        </strong>
      </article>
      <article className="metric-card">
        <span className="metric-label">Períodos</span>
        <strong className="metric-value">
          {demand.scheduledPeriods}/{demand.requiredPeriods}
        </strong>
      </article>
      <article className="metric-card">
        <span className="metric-label">Sin ubicar</span>
        <strong className="metric-value">{demand.unplacedSessions}</strong>
      </article>
    </div>
  );
}
