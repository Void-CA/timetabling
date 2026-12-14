import type { GridReportDto } from "../types";

interface MetricsPanelProps {
  report: GridReportDto;
}

function formatMinutes(minutes: number): string {
  const hours = Math.floor(minutes / 60);
  const rest = minutes % 60;

  if (hours === 0) {
    return `${rest} min`;
  }

  if (rest === 0) {
    return `${hours} h`;
  }

  return `${hours} h ${rest} min`;
}

export function MetricsPanel({ report }: MetricsPanelProps) {
  const items = [
    {
      label: "Extensión",
      value: formatMinutes(report.totalSpanMinutes),
    },
    {
      label: "Capacidad académica",
      value: formatMinutes(report.academicCapacityMinutes),
    },
    {
      label: "Utilización",
      value: `${(report.utilization * 100).toFixed(1)}%`,
    },
    {
      label: "Break",
      value: formatMinutes(report.breakMinutes),
    },
    {
      label: "Eating break",
      value: formatMinutes(report.eatingBreakMinutes),
    },
    {
      label: "Unavailable",
      value: formatMinutes(report.unavailableMinutes),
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
