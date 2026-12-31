import { useState } from "react";
import { formatDuration } from "../../lib/time";
import { Badge } from "../../ui/Badge";
import { cx } from "../../ui/cx";
import { EmptyState } from "../../ui/EmptyState";
import { MetricCard } from "../../ui/MetricCard";
import { panelClass } from "../../ui/Panel";
import { SectionHeading } from "../../ui/SectionHeading";
import { Subnav } from "../../shared/Subnav";
import { BasePatternEditor } from "./components/BasePatternEditor";
import { ExcludedDaysEditor } from "./components/ExcludedDaysEditor";
import { GeneralReservationsEditor } from "./components/GeneralReservationsEditor";
import { WeeklyTemplateGrid } from "./components/WeeklyTemplateGrid";
import { CALENDAR_TABS, type CalendarTab } from "./tabs";
import type { DayPatternDto, ReservedWindowDto, Weekday } from "../../workspace/types";
import { useWorkspace } from "../../workspace/WorkspaceContext";

export function CalendarView() {
  const { workspace, updateCalendar } = useWorkspace();
  const [tab, setTab] = useState<CalendarTab>("base");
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

  return (
    <div className="grid gap-4">
      <p className="text-xs leading-relaxed text-ink-muted">
        La jornada base, los días excluidos y las reservas generales definen la semana operativa.
        Las reglas de sesión de ULSA (máximo 3 períodos, inicios alineados, cruce de descansos) son
        fijas y se aplican al validar el plan.
      </p>

      <Subnav
        items={CALENDAR_TABS}
        active={tab}
        onChange={setTab}
        label="Configuración del calendario"
      />

      <div className="grid items-start gap-5 xl:grid-cols-[minmax(360px,420px)_minmax(0,1fr)]">
        <aside className={cx(panelClass, "min-w-0 p-5")}>
          {tab === "base" ? (
            <section className="grid gap-3">
              <SectionHeading title="Jornada base" meta="se repite en días activos" />
              <BasePatternEditor pattern={calendar.pattern} onChange={updatePattern} />
            </section>
          ) : null}

          {tab === "week" ? (
            <div className="grid gap-5">
              <section className="grid gap-3">
                <SectionHeading title="Días excluidos" meta={activeDaysLabel} />
                <ExcludedDaysEditor
                  excluded={calendar.excludedWeekdays}
                  onChange={updateExcluded}
                />
              </section>

              <GeneralReservationsEditor reserved={calendar.reserved} onChange={updateReserved} />
            </div>
          ) : null}

        </aside>

        <section
          className={cx(panelClass, "grid min-w-0 gap-4 p-5 xl:sticky xl:top-6")}
        >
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
    </div>
  );
}
