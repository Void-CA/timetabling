import type { AvailabilityBoundsDto } from "../../../workspace/types";

export function AvailabilityBoundsTable({ bounds }: { bounds: AvailabilityBoundsDto }) {
  return (
    <div className="grid grid-cols-[1fr_auto] gap-x-4 gap-y-2 text-[13px]">
      <span className="text-ink-muted">Cota de espacios (períodos-espacio/semana)</span>
      <strong className="text-right font-semibold tabular-nums text-ink">
        {bounds.spacePeriodBound}
      </strong>
      <span className="text-ink-muted">Pico simultáneo de espacios</span>
      <strong className="text-right font-semibold tabular-nums text-ink">
        {bounds.peakSpaceBound}
      </strong>
      <span className="text-ink-muted">Cota de docentes (períodos-docente/semana)</span>
      <strong className="text-right font-semibold tabular-nums text-ink">
        {bounds.teacherPeriodBound}
      </strong>
      <span className="text-ink-muted">Pico simultáneo de docentes</span>
      <strong className="text-right font-semibold tabular-nums text-ink">
        {bounds.peakTeacherBound}
      </strong>
    </div>
  );
}
