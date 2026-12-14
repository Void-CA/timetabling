import type { BlockDto, BlockKind } from "../types";

const COLORS: Record<BlockKind, string> = {
  academic: "#1f6f4a",
  break: "#7c9a5e",
  eatingBreak: "#3d7d68",
  unavailable: "#9aab9f",
};

const LABEL_COLORS: Record<BlockKind, string> = {
  academic: "#f6fbf7",
  break: "#f6fbf7",
  eatingBreak: "#f6fbf7",
  unavailable: "#1d3026",
};

const LABELS: Record<BlockKind, string> = {
  academic: "Académico",
  break: "Break",
  eatingBreak: "Eating break",
  unavailable: "Unavailable",
};

const SHORT_LABELS: Record<BlockKind, string> = {
  academic: "A",
  break: "B",
  eatingBreak: "E",
  unavailable: "U",
};

const LEGEND: BlockKind[] = [
  "academic",
  "break",
  "eatingBreak",
  "unavailable",
];

interface GridTimelineProps {
  blocks: BlockDto[];
}

function toMinutes(time: string): number {
  const [hours, minutes] = time.split(":").map(Number);
  return hours * 60 + minutes;
}

function formatHour(minutes: number): string {
  const hours = Math.floor(minutes / 60) % 24;
  const rest = minutes % 60;
  return `${String(hours).padStart(2, "0")}:${String(rest).padStart(2, "0")}`;
}

export function GridTimeline({ blocks }: GridTimelineProps) {
  if (blocks.length === 0) {
    return <div className="empty-state">La plantilla no generó bloques.</div>;
  }

  const start = Math.min(...blocks.map((block) => toMinutes(block.start)));
  const end = Math.max(...blocks.map((block) => toMinutes(block.end)));
  const span = Math.max(1, end - start);
  const width = 1000;
  const height = 170;
  const x = (minutes: number) => ((minutes - start) / span) * width;

  const ticks: number[] = [];
  const firstHour = Math.ceil(start / 60) * 60;

  for (let minute = firstHour; minute <= end; minute += 60) {
    ticks.push(minute);
  }

  return (
    <div className="timeline">
      <svg
        className="timeline-svg"
        viewBox={`0 0 ${width} ${height}`}
        role="img"
        aria-label="Línea de tiempo de la jornada"
      >
        <line
          x1={0}
          y1={92}
          x2={width}
          y2={92}
          className="timeline-axis"
        />

        {ticks.map((tick) => (
          <g key={tick}>
            <line
              x1={x(tick)}
              y1={80}
              x2={x(tick)}
              y2={104}
              className="timeline-tick"
            />
            <text
              x={x(tick)}
              y={128}
              textAnchor="middle"
              className="timeline-label"
            >
              {formatHour(tick)}
            </text>
          </g>
        ))}

        {blocks.map((block, index) => {
          const left = x(toMinutes(block.start));
          const right = x(toMinutes(block.end));
          const blockWidth = Math.max(1, right - left);
          const showLabel = blockWidth > 18;

          return (
            <g key={`${block.start}-${block.end}-${index}`}>
              <rect
                x={left}
                y={52}
                width={blockWidth}
                height={52}
                rx={6}
                fill={COLORS[block.kind]}
                className="timeline-block"
              >
                <title>
                  {`${LABELS[block.kind]} · ${block.start}–${block.end} · ${block.minutes} min`}
                </title>
              </rect>
              {showLabel ? (
                <text
                  x={left + blockWidth / 2}
                  y={82}
                  textAnchor="middle"
                  className="timeline-block-label"
                  fill={LABEL_COLORS[block.kind]}
                >
                  {SHORT_LABELS[block.kind]}
                </text>
              ) : null}
            </g>
          );
        })}
      </svg>

      <div className="legend">
        {LEGEND.map((kind) => (
          <span className="legend-item" key={kind}>
            <span
              className="legend-swatch"
              style={{ backgroundColor: COLORS[kind] }}
            />
            {LABELS[kind]}
          </span>
        ))}
      </div>
    </div>
  );
}
