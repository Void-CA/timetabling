import type { CapacityDto } from "../../types";

export function CapacityTable({ capacity }: { capacity: CapacityDto }) {
  return (
    <div className="capacity-grid">
      <span>Períodos requeridos / programados</span>
      <strong>
        {capacity.requiredPeriods}/{capacity.scheduledPeriods}
      </strong>
      <span>Capacidad de espacios (semana)</span>
      <strong>{capacity.spacePeriodCapacity}</strong>
      <span>Pico simultáneo de espacios</span>
      <strong>{capacity.peakSpaceCapacity}</strong>
      <span>Capacidad de docentes (semana)</span>
      <strong>{capacity.teacherPeriodCapacity}</strong>
      <span>Pico simultáneo de docentes</span>
      <strong>{capacity.peakTeacherCapacity}</strong>
    </div>
  );
}
