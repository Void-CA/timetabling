import { formatDuration } from "../../lib/time";
import { Badge } from "../../ui/Badge";
import { cx } from "../../ui/cx";
import { EmptyState } from "../../ui/EmptyState";
import { MetricCard } from "../../ui/MetricCard";
import { PageHeading } from "../../ui/PageHeading";
import { panelClass } from "../../ui/Panel";
import { SectionHeading } from "../../ui/SectionHeading";
import { BasePatternEditor } from "./components/BasePatternEditor";
import { ExcludedDaysEditor } from "./components/ExcludedDaysEditor";
import { GeneralReservationsEditor } from "./components/GeneralReservationsEditor";
import { SessionPolicyEditor } from "./components/SessionPolicyEditor";
import { WeeklyTemplateGrid } from "./components/WeeklyTemplateGrid";
import type {
  DayPatternDto,
  ReservedWindowDto,
  SessionPolicyDto,
  Weekday,
} from "../../workspace/types";
import { useWorkspace } from "../../workspace/WorkspaceContext";

export function CalendarView() {
  const { workspace, updateCalendar, updateInstitution } = useWorkspace();
  if (!workspace) return null;

  const institution = workspace.parameters.institution;
  const calendar = institution.calendar;
  const temporal = workspace.results.temporal;
  const activeDays = temporal.activeDays.length;
  const activeDaysLabel = `${activeDays} día${activeDays === 1 ? "" : "s"} activo${
    activeDays === 1 ? "" : "s"
  }`;

  const updatePattern = (pattern: DayPatternDto) => {
    updateCalendar({ ...calendar, pattern });
  };

  const updateExcluded = (excludedWeekdays: Weekday[]) => {
    updateCalendar({ ...calendar, excludedWeekdays });
  };

  const updateReserved = (reserved: ReservedWindowDto[]) => {
    updateCalendar({ ...calendar, reserved });
  };

  const updateSessionPolicy = (sessionPolicy: SessionPolicyDto) => {
    updateInstitution({ ...institution, sessionPolicy });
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
            <SectionHeading title="Jornada base" meta="se repite en días activos" />
            <BasePatternEditor pattern={calendar.pattern} onChange={updatePattern} />
          </section>

          <section className="grid gap-3 p-5">
            <SectionHeading title="Días excluidos" meta={activeDaysLabel} />
            <ExcludedDaysEditor
              excluded={calendar.excludedWeekdays}
              onChange={updateExcluded}
            />
          </section>

          <GeneralReservationsEditor reserved={calendar.reserved} onChange={updateReserved} />

          <section className="grid gap-3 p-5">
            <SessionPolicyEditor
              policy={institution.sessionPolicy}
              onChange={updateSessionPolicy}
            />
          </section>
        </aside>

        <section className={cx(panelClass, "grid min-w-0 gap-4 p-5")}>
          <div className="flex flex-wrap items-start justify-between gap-3">
            <div className="grid gap-1">
              <p className="text-[11px] font-semibold uppercase tracking-[0.16em] text-brand-600">
                Grilla semanal derivada
              </p>
              <h3 className="text-lg font-semibold tracking-tight text-ink">
                {activeDaysLabel} · jornada base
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
              label="Capacidad temporal"
              value={formatDuration(temporal.report.temporalCapacityMinutes)}
            />
            <MetricCard
              label="Utilización"
              value={`${(temporal.report.utilization * 100).toFixed(1)}%`}
            />
            <MetricCard
              label="Bloques / ventanas"
              value={`${temporal.report.academicBlocks} / ${temporal.report.academicWindows}`}
            />
          </div>
        </section>
      </div>
    </section>
  );
}
