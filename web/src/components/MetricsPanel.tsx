import { formatDuration } from "../lib/time";
import type { GridReportDto } from "../types";

interface MetricsPanelProps {
  report: GridReportDto;
}

export function MetricsPanel({ report }: MetricsPanelProps) {
  const items = [
    {
      label: "Extensión",
      value: formatDuration(report.totalSpanMinutes),
    },
    {
      label: "Capacidad académica",
      value: formatDuration(report.academicCapacityMinutes),
    },
    {
      label: "Utilización",
      value: `${(report.utilization * 100).toFixed(1)}%`,
    },
    {
      label: "Break",
      value: formatDuration(report.breakMinutes),
    },
    {
      label: "Eating break",
      value: formatDuration(report.eatingBreakMinutes),
    },
    {
      label: "Unavailable",
      value: formatDuration(report.unavailableMinutes),
    },
    {
      label: "Bloques académicos",
      value: String(report.academicBlocks),
    },
    {
      label: "Ventanas",
      value: String(report.capacityWindows),
    },
  ];

  return (
    <section className="metrics">
      {items.map((item) => (
        <article className="metric-card" key={item.label}>
          <span className="metric-label">{item.label}</span>
          <strong className="metric-value">{item.value}</strong>
        </article>
      ))}
    </section>
  );
}
