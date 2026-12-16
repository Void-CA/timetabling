import { formatDuration } from "../../../lib/time";
import { weekdayLabel } from "../../lib";
import type {
  ReservedWindowDto,
  TemporalPatternPreviewDto,
  Weekday,
} from "../../types";
import { GridTimeline } from "../GridTimeline";

interface DerivedGridPanelProps {
  weekday: Weekday;
  patternName: string;
  preview: TemporalPatternPreviewDto;
  reserved: ReservedWindowDto[];
  notice: string | null;
}

export function DerivedGridPanel({
  weekday,
  patternName,
  preview,
  reserved,
  notice,
}: DerivedGridPanelProps) {
  return (
    <div className="derived-grid-panel">
      <div className="panel-heading derived-heading">
        <div>
          <p className="eyebrow">Grilla derivada</p>
          <h3>
            {weekdayLabel(weekday)} · patrón “{patternName}”
          </h3>
        </div>
        {notice ? <span className="badge warning">{notice}</span> : null}
      </div>

      <GridTimeline blocks={preview.blocks} reserved={reserved} />

      <div className="metrics compact-metrics">
        <article className="metric-card">
          <span className="metric-label">Jornada</span>
          <strong className="metric-value">
            {formatDuration(preview.report.totalSpanMinutes)}
          </strong>
        </article>
        <article className="metric-card">
          <span className="metric-label">Capacidad académica</span>
          <strong className="metric-value">
            {formatDuration(preview.report.academicCapacityMinutes)}
          </strong>
        </article>
        <article className="metric-card">
          <span className="metric-label">Utilización</span>
          <strong className="metric-value">
            {(preview.report.utilization * 100).toFixed(1)}%
          </strong>
        </article>
        <article className="metric-card">
          <span className="metric-label">Bloques / ventanas</span>
          <strong className="metric-value">
            {preview.report.academicBlocks} / {preview.report.capacityWindows}
          </strong>
        </article>
      </div>

      <div className="derived-reserved-list">
        <span className="mini-label">Reservas efectivas del día</span>
        {reserved.length === 0 ? (
          <p className="muted">Sin reservas para este día.</p>
        ) : (
          <div className="reserved-chips">
            {reserved.map((window, index) => (
              <span className="reserved-chip" key={index}>
                {window.start}–{window.end} · {window.purpose}
              </span>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
