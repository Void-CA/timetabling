import { formatDuration } from "../../lib/time";
import { BasePatternEditor } from "../components/calendar/BasePatternEditor";
import { ExcludedDaysEditor } from "../components/calendar/ExcludedDaysEditor";
import { GeneralReservationsEditor } from "../components/calendar/GeneralReservationsEditor";
import { WeeklyTemplateGrid } from "../components/calendar/WeeklyTemplateGrid";
import type {
  DayPatternDto,
  ReservedWindowDto,
  Weekday,
} from "../types";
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
    <section className="page-section">
      <div className="page-heading">
        <div>
          <p className="eyebrow">01 · Capa temporal</p>
          <h2>Calendario</h2>
          <p className="muted">
            Una jornada base, días excluidos y reservas generales reconstruyen toda la
            semana.
          </p>
        </div>
      </div>

      <div className="calendar-workbench">
        <aside className="panel calendar-config">
          <section className="config-block">
            <div className="config-heading">
              <h3>Jornada base</h3>
              <span className="muted">Se repite en días activos</span>
            </div>
            <BasePatternEditor pattern={calendar.pattern} onChange={updatePattern} />
          </section>

          <section className="config-block">
            <div className="config-heading">
              <h3>Días excluidos</h3>
              <span className="muted">{activeDays} días activos</span>
            </div>
            <ExcludedDaysEditor
              excluded={calendar.excludedWeekdays}
              onChange={updateExcluded}
            />
            <p className="muted">
              Los días no excluidos usan la jornada base. El seed ULSA excluye viernes,
              sábado y domingo.
            </p>
          </section>

          <section className="config-block">
            <GeneralReservationsEditor
              reserved={calendar.reserved}
              onChange={updateReserved}
            />
          </section>
        </aside>

        <section className="panel calendar-result">
          <div className="panel-heading derived-heading">
            <div>
              <p className="eyebrow">Grilla semanal derivada</p>
              <h3>
                {activeDays} día{activeDays === 1 ? "" : "s"} activo
                {activeDays === 1 ? "" : "s"} · jornada base
              </h3>
            </div>
            {calendar.reserved.length > 0 ? (
              <span className="badge warning">
                {calendar.reserved.length} reserva
                {calendar.reserved.length === 1 ? "" : "s"}
              </span>
            ) : null}
          </div>

          {activeDays === 0 ? (
            <div className="empty-state">
              Todos los días están excluidos. Activá al menos uno para ver la grilla.
            </div>
          ) : (
            <WeeklyTemplateGrid blocks={temporal.blocks} days={temporal.activeDays} />
          )}

          <div className="metrics compact-metrics">
            <article className="metric-card">
              <span className="metric-label">Jornada</span>
              <strong className="metric-value">
                {formatDuration(temporal.report.totalSpanMinutes)}
              </strong>
            </article>
            <article className="metric-card">
              <span className="metric-label">Capacidad académica</span>
              <strong className="metric-value">
                {formatDuration(temporal.report.academicCapacityMinutes)}
              </strong>
            </article>
            <article className="metric-card">
              <span className="metric-label">Utilización</span>
              <strong className="metric-value">
                {(temporal.report.utilization * 100).toFixed(1)}%
              </strong>
            </article>
            <article className="metric-card">
              <span className="metric-label">Bloques / ventanas</span>
              <strong className="metric-value">
                {temporal.report.academicBlocks} / {temporal.report.capacityWindows}
              </strong>
            </article>
          </div>
        </section>
      </div>
    </section>
  );
}
