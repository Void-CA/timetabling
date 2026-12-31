import type { DemandSummaryDto } from "../../../workspace/types";
import { percent } from "../../../workspace/format";
import { MetricCard } from "../../../ui/MetricCard";

export function DemandCards({ demand }: { demand: DemandSummaryDto }) {
  return (
    <div className="grid grid-cols-2 gap-3 sm:grid-cols-4">
      <MetricCard label="Cobertura" value={percent(demand.completionRatio)} />
      <MetricCard
        label="Sesiones"
        value={`${demand.scheduledSessions}/${demand.requiredSessions}`}
      />
      <MetricCard
        label="Períodos"
        value={`${demand.scheduledPeriods}/${demand.requiredPeriods}`}
      />
      <MetricCard label="Sin ubicar" value={demand.unplacedSessions} />
    </div>
  );
}
