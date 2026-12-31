import { cx } from "../../../ui/cx";
import type {
  CurriculumEntryDto,
  InstitutionDto,
  ProgramDto,
} from "../../../workspace/types";
import {
  areaColor,
  isLatePrerequisite,
  placementIndex,
  termTitle,
  truncateLabel,
} from "../curriculum";

const PAD_X = 20;
const TOP = 34;
const NODE_W = 200;
const NODE_H = 52;
const GAP_X = 72;
const GAP_Y = 12;

interface CurriculumDagProps {
  institution: InstitutionDto;
  program: ProgramDto;
  entries: CurriculumEntryDto[];
  selectedSubjectId: string | null;
  onSelect: (subjectId: string) => void;
}

interface NodePosition {
  entry: CurriculumEntryDto;
  x: number;
  y: number;
}

export function CurriculumDag({
  institution,
  program,
  entries,
  selectedSubjectId,
  onSelect,
}: CurriculumDagProps) {
  if (entries.length === 0) {
    return (
      <div className="grid min-h-52 place-items-center rounded-xl border border-dashed border-line bg-surface-soft p-6 text-center text-sm text-ink-faint">
        Agregá materias a la malla para ver el grafo de prerrequisitos.
      </div>
    );
  }

  const subjectById = new Map(institution.subjects.map((subject) => [subject.id, subject]));
  const maxLevel = Math.max(...entries.map((entry) => placementIndex(entry.year, entry.term)), 1);
  const levelCount = Math.max(maxLevel, 1);
  const byLevel = new Map<number, CurriculumEntryDto[]>();
  for (let level = 1; level <= levelCount; level += 1) {
    byLevel.set(
      level,
      entries
        .filter((entry) => placementIndex(entry.year, entry.term) === level)
        .sort((left, right) => {
          const leftName = subjectById.get(left.subjectId)?.name ?? left.subjectId;
          const rightName = subjectById.get(right.subjectId)?.name ?? right.subjectId;
          return leftName.localeCompare(rightName, "es");
        }),
    );
  }

  const positions = new Map<string, NodePosition>();
  let maxRows = 1;
  for (let level = 1; level <= levelCount; level += 1) {
    const items = byLevel.get(level) ?? [];
    maxRows = Math.max(maxRows, items.length);
    items.forEach((entry, index) => {
      positions.set(entry.subjectId, {
        entry,
        x: PAD_X + (level - 1) * (NODE_W + GAP_X),
        y: TOP + index * (NODE_H + GAP_Y),
      });
    });
  }

  const width = PAD_X * 2 + levelCount * NODE_W + (levelCount - 1) * GAP_X;
  const height = TOP + maxRows * (NODE_H + GAP_Y) - GAP_Y + 20;

  const edges: {
    key: string;
    from: NodePosition;
    to: NodePosition;
    warning: boolean;
  }[] = [];
  for (const entry of entries) {
    const to = positions.get(entry.subjectId);
    if (!to) continue;
    for (const prerequisiteId of entry.prerequisites) {
      const from = positions.get(prerequisiteId);
      if (!from) continue;
      edges.push({
        key: `${prerequisiteId}->${entry.subjectId}`,
        from,
        to,
        warning: isLatePrerequisite(from.entry, to.entry),
      });
    }
  }

  return (
    <div className="min-w-0 overflow-x-auto rounded-xl border border-line bg-surface p-2">
      <svg
        width={width}
        height={height}
        viewBox={`0 0 ${width} ${height}`}
        role="img"
        aria-label={`Grafo de prerrequisitos de ${program.name}`}
        className="block"
      >
        <defs>
          <marker
            id="curriculum-dag-arrow"
            viewBox="0 0 10 10"
            refX="9"
            refY="5"
            markerWidth="7"
            markerHeight="7"
            orient="auto-start-reverse"
          >
            <path d="M 0 0 L 10 5 L 0 10 z" className="fill-ink-faint" />
          </marker>
          <marker
            id="curriculum-dag-arrow-warning"
            viewBox="0 0 10 10"
            refX="9"
            refY="5"
            markerWidth="7"
            markerHeight="7"
            orient="auto-start-reverse"
          >
            <path d="M 0 0 L 10 5 L 0 10 z" className="fill-warning" />
          </marker>
        </defs>

        {Array.from({ length: levelCount }, (_, index) => index + 1).map((level) => (
          <text
            key={level}
            x={PAD_X + (level - 1) * (NODE_W + GAP_X)}
            y={16}
            className="fill-ink-faint text-[10px] font-semibold uppercase tracking-[0.08em]"
          >
            {termTitle(Math.floor((level - 1) / 3) + 1, ((level - 1) % 3) + 1)}
          </text>
        ))}

        {edges.map((edge) => {
          const x1 = edge.from.x + NODE_W;
          const y1 = edge.from.y + NODE_H / 2;
          const x2 = edge.to.x;
          const y2 = edge.to.y + NODE_H / 2;
          const forward = x2 >= x1;
          const offset = forward ? Math.max(28, (x2 - x1) / 2) : 56;
          const path = forward
            ? `M ${x1} ${y1} C ${x1 + offset} ${y1}, ${x2 - offset} ${y2}, ${x2} ${y2}`
            : `M ${x1} ${y1} C ${x1 + offset} ${y1}, ${x2 - offset} ${y2}, ${x2} ${y2}`;
          return (
            <path
              key={edge.key}
              d={path}
              fill="none"
              strokeWidth={1.5}
              markerEnd={
                edge.warning
                  ? "url(#curriculum-dag-arrow-warning)"
                  : "url(#curriculum-dag-arrow)"
              }
              className={edge.warning ? "stroke-warning" : "stroke-line-strong"}
            />
          );
        })}

        {entries.map((entry) => {
          const position = positions.get(entry.subjectId);
          if (!position) return null;
          const subject = subjectById.get(entry.subjectId);
          const active = selectedSubjectId === entry.subjectId;
          const color = areaColor(subject?.areaId ?? "", institution.areas);
          return (
            <g
              key={entry.subjectId}
              className="group cursor-pointer"
              onClick={() => onSelect(entry.subjectId)}
            >
              <title>
                {subject?.name ?? entry.subjectId} ({entry.subjectId})
              </title>
              <rect
                x={position.x}
                y={position.y}
                width={NODE_W}
                height={NODE_H}
                rx={10}
                strokeWidth={active ? 2 : 1}
                className={cx(
                  "fill-surface transition-colors group-hover:stroke-brand-600",
                  active ? "stroke-brand-600" : "stroke-line",
                )}
              />
              <rect
                x={position.x}
                y={position.y}
                width={5}
                height={NODE_H}
                rx={2}
                style={{ fill: color }}
              />
              <text
                x={position.x + 16}
                y={position.y + 22}
                className="pointer-events-none fill-ink text-[12px] font-semibold"
              >
                {truncateLabel(subject?.name ?? entry.subjectId, 25)}
              </text>
              <text
                x={position.x + 16}
                y={position.y + 38}
                className="pointer-events-none fill-ink-faint text-[10px]"
              >
                {truncateLabel(
                  `${entry.subjectId}${subject ? ` · ${subject.weeklyPeriods} períodos` : ""}`,
                  30,
                )}
              </text>
            </g>
          );
        })}
      </svg>
      <p className="px-1 pb-1 text-[11px] text-ink-faint">
        Las flechas van de la materia prerrequisito a la materia que la requiere. Las flechas
        ámbar indican un prerrequisito en el mismo cuatrimestre o en uno posterior.
      </p>
    </div>
  );
}
