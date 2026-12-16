import { formatDuration } from "../../lib/time";
import { Badge } from "../../ui/Badge";
import { cx } from "../../ui/cx";
import { EmptyState } from "../../ui/EmptyState";
import { MetricCard } from "../../ui/MetricCard";
import { PageHeading } from "../../ui/PageHeading";
import { panelClass } from "../../ui/Panel";
import { BasePatternEditor } from "../components/calendar/BasePatternEditor";
import { ExcludedDaysEditor } from "../components/calendar/ExcludedDaysEditor";
import { GeneralReservationsEditor } from "../components/calendar/GeneralReservationsEditor";
import { WeeklyTemplateGrid } from "../components/calendar/WeeklyTemplateGrid";
import type { DayPatternDto, ReservedWindowDto, Weekday } from "../types";
import { useWorkspace } from "../WorkspaceContext";

export function CalendarView() {
  const { workspace, updateCalendar } = useWorkspace();
  if (!workspace) return null;

  const calendar = workspace.parameters.institution.calendar;
  const temporal = workspace.results.temporal;
  const activeDays = temporal.activeDays.length;

  const updatePattern = (pattern: DayPatternDto) => {
    updateCalendar({ ...calendar, pattern });
  };

  const updateExcluded = (excludedWeekdays: Weekday[]) => {
    updateCalendar({ ...calendar, excludedWeekdays });
  };

  const updateReserved = (reserved: ReservedWindowDto[]) => {
    updateCalendar({ ...calendar, reserved });
  };

  return (
    <section className="grid gap-5">
      <PageHeading
        eyebrow="01 · Capa temporal"
        title="Calendario"
        description="Una jornada base, días excluidos y reservas generales reconstruyen toda la semana."
      />

      <div className="grid items-start gap-5 xl:grid-cols-[minmax(380px,450px)_minmax(0,1fr)]">
        <aside className={cx(panelClass, "divide-y divide-line overflow-hidden")}>
          <section className="grid gap-3 p-5">
            <div className="flex items-center justify-between gap-3">
              <h3 className="text-sm font-semibold text-ink">Jornada base</h3>
              <span className="whitespace-nowrap text-[11px] text-ink-faint">
                se repite en días activos
              </span>
            </div>
            <BasePatternEditor pattern={calendar.pattern} onChange={updatePattern} />
          </section>

          <section className="grid gap-3 p-5">
            <div className="flex items-center justify-between gap-3">
              <h3 className="text-sm font-semibold text-ink">Días excluidos</h3>
              <span className="whitespace-nowrap text-[11px] text-ink-faint">
                {activeDays} día{activeDays === 1 ? "" : "s"} activo
                {activeDays === 1 ? "" : "s"}
              </span>
            </div>
            <ExcludedDaysEditor
              excluded={calendar.excludedWeekdays}
              onChange={updateExcluded}
            />
          </section>

          <GeneralReservationsEditor reserved={calendar.reserved} onChange={updateReserved} />
        </aside>

        <section className={cx(panelClass, "grid min-w-0 gap-4 p-5")}>
          <div className="flex flex-wrap items-start justify-between gap-3">
            <div className="grid gap-1">
              <p className="text-[11px] font-semibold uppercase tracking-[0.16em] text-brand-600">
                Grilla semanal derivada
              </p>
              <h3 className="text-lg font-semibold tracking-tight text-ink">
                {activeDays} día{activeDays === 1 ? "" : "s"} activo
                {activeDays === 1 ? "" : "s"} · jornada base
              </h3>
            </div>
            {calendar.reserved.length > 0 ? (
              <Badge tone="warning">
                {calendar.reserved.length} reserva
                {calendar.reserved.length === 1 ? "" : "s"}
              </Badge>
            ) : null}
          </div>

          {activeDays === 0 ? (
            <EmptyState>
              Todos los días están excluidos. Activá al menos uno para ver la grilla.
            </EmptyState>
          ) : (
            <WeeklyTemplateGrid blocks={temporal.blocks} days={temporal.activeDays} />
          )}

          <div className="grid grid-cols-2 gap-3 border-t border-line pt-4 sm:grid-cols-4">
            <MetricCard label="Jornada" value={formatDuration(temporal.report.totalSpanMinutes)} />
            <MetricCard
              label="Capacidad académica"
              value={formatDuration(temporal.report.academicCapacityMinutes)}
            />
            <MetricCard
              label="Utilización"
              value={`${(temporal.report.utilization * 100).toFixed(1)}%`}
            />
            <MetricCard
              label="Bloques / ventanas"
              value={`${temporal.report.academicBlocks} / ${temporal.report.capacityWindows}`}
            />
          </div>
        </section>
      </div>
    </section>
  );
}
