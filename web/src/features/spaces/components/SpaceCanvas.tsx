import { useRef, useState, type PointerEvent as ReactPointerEvent } from "react";
import type {
  SpaceDto,
  SpacePlacementDto,
  SpatialCanvasDto,
} from "../../../workspace/types";
import { cx } from "../../../ui/cx";

const SNAP = 10;
const MIN_SIZE = 40;

interface Point {
  x: number;
  y: number;
}

type Interaction =
  | {
      kind: "move" | "resize";
      pointerId: number;
      origin: Point;
      start: SpacePlacementDto;
    }
  | {
      kind: "create";
      pointerId: number;
      origin: Point;
      current: Point;
    };

export interface CreateRect {
  x: number;
  y: number;
  width: number;
  height: number;
}

interface SpaceCanvasProps {
  canvas: SpatialCanvasDto;
  placements: SpacePlacementDto[];
  spaces: SpaceDto[];
  selectedSpaceId: string | null;
  sessionCounts: Record<string, number>;
  showAssignments: boolean;
  onSelect: (spaceId: string | null) => void;
  onCommit: (placements: SpacePlacementDto[]) => void;
  onCreate: (rect: CreateRect) => void;
}

function clamp(value: number, min: number, max: number): number {
  return Math.min(Math.max(value, min), Math.max(min, max));
}

function snap(value: number): number {
  return Math.round(value / SNAP) * SNAP;
}

function truncate(text: string, maxChars: number): string {
  if (maxChars <= 1) return "";
  return text.length > maxChars ? `${text.slice(0, Math.max(1, maxChars - 1))}…` : text;
}

function placementsEqual(left: SpacePlacementDto[], right: SpacePlacementDto[]): boolean {
  return (
    left.length === right.length &&
    left.every((item, index) => {
      const other = right[index];
      return (
        other !== undefined &&
        item.spaceId === other.spaceId &&
        item.x === other.x &&
        item.y === other.y &&
        item.width === other.width &&
        item.height === other.height
      );
    })
  );
}

function draftRect(origin: Point, current: Point, canvas: SpatialCanvasDto): CreateRect {
  const left = clamp(Math.min(origin.x, current.x), 0, canvas.width);
  const top = clamp(Math.min(origin.y, current.y), 0, canvas.height);
  const right = clamp(Math.max(origin.x, current.x), 0, canvas.width);
  const bottom = clamp(Math.max(origin.y, current.y), 0, canvas.height);
  return {
    x: Math.round(left),
    y: Math.round(top),
    width: Math.round(right - left),
    height: Math.round(bottom - top),
  };
}

function snappedCreateRect(origin: Point, current: Point, canvas: SpatialCanvasDto): CreateRect | null {
  const draft = draftRect(origin, current, canvas);
  if (draft.width < MIN_SIZE || draft.height < MIN_SIZE) return null;
  const x = clamp(snap(draft.x), 0, canvas.width - MIN_SIZE);
  const y = clamp(snap(draft.y), 0, canvas.height - MIN_SIZE);
  const width = Math.min(clamp(snap(draft.width), MIN_SIZE, canvas.width), canvas.width - x);
  const height = Math.min(clamp(snap(draft.height), MIN_SIZE, canvas.height), canvas.height - y);
  return { x, y, width, height };
}

export function SpaceCanvas({
  canvas,
  placements,
  spaces,
  selectedSpaceId,
  sessionCounts,
  showAssignments,
  onSelect,
  onCommit,
  onCreate,
}: SpaceCanvasProps) {
  const svgRef = useRef<SVGSVGElement | null>(null);
  const [interaction, setInteraction] = useState<Interaction | null>(null);
  const [preview, setPreview] = useState<SpacePlacementDto[] | null>(null);

  const spaceById = new Map(spaces.map((space) => [space.id, space]));
  const visiblePlacements = preview ?? placements;
  const draft =
    interaction?.kind === "create"
      ? draftRect(interaction.origin, interaction.current, canvas)
      : null;

  const toSvgPoint = (event: ReactPointerEvent): Point | null => {
    const svg = svgRef.current;
    if (!svg) return null;
    const matrix = svg.getScreenCTM();
    if (!matrix) return null;
    const point = svg.createSVGPoint();
    point.x = event.clientX;
    point.y = event.clientY;
    const transformed = point.matrixTransform(matrix.inverse());
    return { x: transformed.x, y: transformed.y };
  };

  const beginMove = (event: ReactPointerEvent, placement: SpacePlacementDto) => {
    if (event.button !== 0) return;
    event.stopPropagation();
    const point = toSvgPoint(event);
    if (!point) return;
    svgRef.current?.setPointerCapture(event.pointerId);
    onSelect(placement.spaceId);
    setInteraction({
      kind: "move",
      pointerId: event.pointerId,
      origin: point,
      start: placement,
    });
    setPreview(placements.map((item) => ({ ...item })));
  };

  const beginResize = (event: ReactPointerEvent, placement: SpacePlacementDto) => {
    if (event.button !== 0) return;
    event.stopPropagation();
    const point = toSvgPoint(event);
    if (!point) return;
    svgRef.current?.setPointerCapture(event.pointerId);
    setInteraction({
      kind: "resize",
      pointerId: event.pointerId,
      origin: point,
      start: placement,
    });
    setPreview(placements.map((item) => ({ ...item })));
  };

  const beginCreate = (event: ReactPointerEvent) => {
    if (event.button !== 0) return;
    const point = toSvgPoint(event);
    if (!point) return;
    svgRef.current?.setPointerCapture(event.pointerId);
    setInteraction({
      kind: "create",
      pointerId: event.pointerId,
      origin: point,
      current: point,
    });
  };

  const handlePointerMove = (event: ReactPointerEvent<SVGSVGElement>) => {
    if (!interaction || event.pointerId !== interaction.pointerId) return;
    const point = toSvgPoint(event);
    if (!point) return;

    if (interaction.kind === "create") {
      setInteraction({ ...interaction, current: point });
      return;
    }

    const dx = point.x - interaction.origin.x;
    const dy = point.y - interaction.origin.y;
    const start = interaction.start;

    if (interaction.kind === "move") {
      const x = clamp(snap(start.x + dx), 0, canvas.width - start.width);
      const y = clamp(snap(start.y + dy), 0, canvas.height - start.height);
      setPreview(
        placements.map((item) =>
          item.spaceId === start.spaceId ? { ...item, x, y } : item,
        ),
      );
    } else {
      const width = clamp(snap(start.width + dx), MIN_SIZE, canvas.width - start.x);
      const height = clamp(snap(start.height + dy), MIN_SIZE, canvas.height - start.y);
      setPreview(
        placements.map((item) =>
          item.spaceId === start.spaceId ? { ...item, width, height } : item,
        ),
      );
    }
  };

  const finishInteraction = (event: ReactPointerEvent<SVGSVGElement>, cancelled: boolean) => {
    if (!interaction || event.pointerId !== interaction.pointerId) return;
    if (svgRef.current?.hasPointerCapture(event.pointerId)) {
      svgRef.current.releasePointerCapture(event.pointerId);
    }

    if (!cancelled) {
      if (interaction.kind === "create") {
        const rect = snappedCreateRect(interaction.origin, interaction.current, canvas);
        if (rect) {
          onCreate(rect);
        } else {
          onSelect(null);
        }
      } else if (preview && !placementsEqual(preview, placements)) {
        onCommit(preview);
      }
    }

    setInteraction(null);
    setPreview(null);
  };

  return (
    <svg
      ref={svgRef}
      viewBox={`0 0 ${canvas.width} ${canvas.height}`}
      preserveAspectRatio="xMidYMid meet"
      className="h-auto w-full touch-none select-none rounded-xl border border-line bg-surface-soft"
      role="img"
      aria-label="Plano espacial de los espacios institucionales"
      onPointerMove={handlePointerMove}
      onPointerUp={(event) => finishInteraction(event, false)}
      onPointerCancel={(event) => finishInteraction(event, true)}
    >
      <defs>
        <pattern id="spatial-grid" width={20} height={20} patternUnits="userSpaceOnUse">
          <path d="M 20 0 L 0 0 0 20" fill="none" stroke="#dde3e0" strokeWidth={1} />
        </pattern>
      </defs>

      <rect
        x={0}
        y={0}
        width={canvas.width}
        height={canvas.height}
        fill="#f7f9f8"
      />
      <rect
        x={0}
        y={0}
        width={canvas.width}
        height={canvas.height}
        fill="url(#spatial-grid)"
        className="cursor-crosshair"
        onPointerDown={beginCreate}
      />

      {visiblePlacements.map((placement) => {
        const space = spaceById.get(placement.spaceId);
        if (!space) return null;
        const selected = placement.spaceId === selectedSpaceId;
        const count = sessionCounts[placement.spaceId] ?? 0;
        const nameChars = Math.floor((placement.width - 20) / 7);
        const metaChars = Math.floor((placement.width - 20) / 5.5);
        const canShowAssignments = showAssignments && count > 0;

        return (
          <g key={placement.spaceId}>
            <rect
              x={placement.x}
              y={placement.y}
              width={placement.width}
              height={placement.height}
              rx={10}
              strokeWidth={selected ? 2.5 : 1.5}
              className={cx(
                "cursor-move transition-colors",
                selected
                  ? "fill-brand-50 stroke-brand-600"
                  : "fill-surface stroke-line-strong hover:stroke-brand-600",
              )}
              onPointerDown={(event) => beginMove(event, placement)}
            />
            <text
              x={placement.x + 10}
              y={placement.y + 20}
              className="pointer-events-none select-none fill-ink text-[12px] font-semibold"
            >
              {truncate(space.name || space.id, nameChars)}
            </text>
            {placement.height >= 52 ? (
              <text
                x={placement.x + 10}
                y={placement.y + 37}
                className="pointer-events-none select-none fill-ink-faint text-[10px]"
              >
                {truncate(
                  `${space.capacity} pers.${
                    space.tags.length ? ` · ${space.tags.join(", ")}` : ""
                  }`,
                  metaChars,
                )}
              </text>
            ) : null}
            {canShowAssignments ? (
              <g className="pointer-events-none select-none">
                <circle
                  cx={placement.x + placement.width - 16}
                  cy={placement.y + 16}
                  r={11}
                  className="fill-brand-700"
                />
                <text
                  x={placement.x + placement.width - 16}
                  y={placement.y + 20}
                  textAnchor="middle"
                  className="fill-white text-[10px] font-semibold"
                >
                  {count}
                </text>
              </g>
            ) : null}
            {selected && interaction?.kind !== "create" ? (
              <rect
                x={placement.x + placement.width - 18}
                y={placement.y + placement.height - 18}
                width={14}
                height={14}
                rx={3}
                strokeWidth={2}
                className="cursor-nwse-resize fill-brand-600 stroke-surface"
                onPointerDown={(event) => beginResize(event, placement)}
              />
            ) : null}
          </g>
        );
      })}

      {draft ? (
        <rect
          x={draft.x}
          y={draft.y}
          width={draft.width}
          height={draft.height}
          rx={10}
          strokeWidth={1.5}
          strokeDasharray="6 5"
          className="pointer-events-none fill-brand-50/60 stroke-brand-600"
        />
      ) : null}
    </svg>
  );
}
