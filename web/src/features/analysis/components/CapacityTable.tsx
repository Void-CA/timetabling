import type { CapacityDto } from "../../../workspace/types";

export function CapacityTable({ capacity }: { capacity: CapacityDto }) {
  return (
    <div className="grid grid-cols-[1fr_auto] gap-x-4 gap-y-2 text-[13px]">
      <span className="text-ink-muted">Períodos requeridos / programados</span>
      <strong className="text-right font-semibold tabular-nums text-ink">
        {capacity.requiredPeriods}/{capacity.scheduledPeriods}
      </strong>
      <span className="text-ink-muted">Capacidad de espacios (semana)</span>
      <strong className="text-right font-semibold tabular-nums text-ink">
        {capacity.spacePeriodCapacity}
      </strong>
      <span className="text-ink-muted">Pico simultáneo de espacios</span>
      <strong className="text-right font-semibold tabular-nums text-ink">
        {capacity.peakSpaceCapacity}
      </strong>
      <span className="text-ink-muted">Capacidad de docentes (semana)</span>
      <strong className="text-right font-semibold tabular-nums text-ink">
        {capacity.teacherPeriodCapacity}
      </strong>
      <span className="text-ink-muted">Pico simultáneo de docentes</span>
      <strong className="text-right font-semibold tabular-nums text-ink">
        {capacity.peakTeacherCapacity}
      </strong>
    </div>
  );
}
