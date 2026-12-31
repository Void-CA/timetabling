import {
  useRef,
  useState,
  type KeyboardEvent,
  type PointerEvent as ReactPointerEvent,
} from "react";
import type {
  SpaceDto,
  SpacePlacementDto,
  SpatialGridDto,
} from "../../../workspace/types";
import { cx } from "../../../ui/cx";
import { spaceKindLabel } from "../../../workspace/spaceKinds";

export interface GridRect {
  col: number;
  row: number;
  colSpan: number;
  rowSpan: number;
}

interface CellPoint {
  col: number;
  row: number;
}

type Interaction =
  | {
      kind: "move" | "resize";
      pointerId: number;
      origin: CellPoint;
      start: SpacePlacementDto;
    }
  | {
      kind: "create";
      pointerId: number;
      origin: CellPoint;
      current: CellPoint;
    };

interface SpaceGridProps {
  grid: SpatialGridDto;
  placements: SpacePlacementDto[];
  spaces: SpaceDto[];
  selectedSpaceId: string | null;
  sessionCounts: Record<string, number>;
  showAssignments: boolean;
  onSelect: (spaceId: string | null) => void;
  onCommit: (placements: SpacePlacementDto[]) => void;
  onCreate: (rect: GridRect) => void;
}

function clamp(value: number, min: number, max: number): number {
  return Math.min(Math.max(value, min), Math.max(min, max));
}

function overlaps(a: GridRect, b: GridRect): boolean {
  return (
    a.col < b.col + b.colSpan &&
    a.col + a.colSpan > b.col &&
    a.row < b.row + b.rowSpan &&
    a.row + a.rowSpan > b.row
  );
}

function isFree(
  rect: GridRect,
  placements: SpacePlacementDto[],
  ignoreSpaceId?: string,
): boolean {
  return placements.every(
    (placement) =>
      placement.spaceId === ignoreSpaceId || !overlaps(rect, placement),
  );
}

function rectFromCells(origin: CellPoint, current: CellPoint): GridRect {
  const col = Math.min(origin.col, current.col);
  const row = Math.min(origin.row, current.row);
  return {
    col,
    row,
    colSpan: Math.abs(current.col - origin.col) + 1,
    rowSpan: Math.abs(current.row - origin.row) + 1,
  };
}

function placementsEqual(
  left: SpacePlacementDto[],
  right: SpacePlacementDto[],
): boolean {
  return (
    left.length === right.length &&
    left.every((item, index) => {
      const other = right[index];
      return (
        other !== undefined &&
        item.spaceId === other.spaceId &&
        item.col === other.col &&
        item.row === other.row &&
        item.colSpan === other.colSpan &&
        item.rowSpan === other.rowSpan
      );
    })
  );
}

const MOVES: Record<string, [number, number]> = {
  ArrowLeft: [-1, 0],
  ArrowRight: [1, 0],
  ArrowUp: [0, -1],
  ArrowDown: [0, 1],
};

export function SpaceGrid({
  grid,
  placements,
  spaces,
  selectedSpaceId,
  sessionCounts,
  showAssignments,
  onSelect,
  onCommit,
  onCreate,
}: SpaceGridProps) {
  const containerRef = useRef<HTMLDivElement | null>(null);
  const [interaction, setInteraction] = useState<Interaction | null>(null);
  const [preview, setPreview] = useState<SpacePlacementDto[] | null>(null);

  const spaceById = new Map(spaces.map((space) => [space.id, space]));
  const visiblePlacements = preview ?? placements;
  const draft =
    interaction?.kind === "create"
      ? rectFromCells(interaction.origin, interaction.current)
      : null;

  const gridTemplate = {
    gridTemplateColumns: `repeat(${grid.columns}, minmax(0, 1fr))`,
    gridTemplateRows: `repeat(${grid.rows}, minmax(0, 1fr))`,
  };

  const cellFromPointer = (event: ReactPointerEvent): CellPoint | null => {
    const container = containerRef.current;
    if (!container) return null;
    const bounds = container.getBoundingClientRect();
    if (bounds.width <= 0 || bounds.height <= 0) return null;
    const x = ((event.clientX - bounds.left) / bounds.width) * grid.columns;
    const y = ((event.clientY - bounds.top) / bounds.height) * grid.rows;
    return {
      col: clamp(Math.floor(x), 0, grid.columns - 1),
      row: clamp(Math.floor(y), 0, grid.rows - 1),
    };
  };

  const capturePointer = (pointerId: number) => {
    containerRef.current?.setPointerCapture(pointerId);
  };

  const beginMove = (
    event: ReactPointerEvent,
    placement: SpacePlacementDto,
  ) => {
    if (event.button !== 0) return;
    event.stopPropagation();
    const cell = cellFromPointer(event);
    if (!cell) return;
    capturePointer(event.pointerId);
    onSelect(placement.spaceId);
    setInteraction({
      kind: "move",
      pointerId: event.pointerId,
      origin: cell,
      start: placement,
    });
    setPreview(placements.map((item) => ({ ...item })));
  };

  const beginResize = (
    event: ReactPointerEvent,
    placement: SpacePlacementDto,
  ) => {
    if (event.button !== 0) return;
    event.stopPropagation();
    const cell = cellFromPointer(event);
    if (!cell) return;
    capturePointer(event.pointerId);
    onSelect(placement.spaceId);
    setInteraction({
      kind: "resize",
      pointerId: event.pointerId,
      origin: cell,
      start: placement,
    });
    setPreview(placements.map((item) => ({ ...item })));
  };

  const beginCreate = (event: ReactPointerEvent) => {
    if (event.button !== 0) return;
    const cell = cellFromPointer(event);
    if (!cell) return;
    capturePointer(event.pointerId);
    setInteraction({
      kind: "create",
      pointerId: event.pointerId,
      origin: cell,
      current: cell,
    });
  };

  const handlePointerMove = (event: ReactPointerEvent<HTMLDivElement>) => {
    if (!interaction || event.pointerId !== interaction.pointerId) return;
    const cell = cellFromPointer(event);
    if (!cell) return;

    if (interaction.kind === "create") {
      if (
        cell.col !== interaction.current.col ||
        cell.row !== interaction.current.row
      ) {
        setInteraction({ ...interaction, current: cell });
      }
      return;
    }

    const deltaCol = cell.col - interaction.origin.col;
    const deltaRow = cell.row - interaction.origin.row;
    const start = interaction.start;

    const candidate: SpacePlacementDto =
      interaction.kind === "move"
        ? {
            ...start,
            col: clamp(start.col + deltaCol, 0, grid.columns - start.colSpan),
            row: clamp(start.row + deltaRow, 0, grid.rows - start.rowSpan),
          }
        : {
            ...start,
            colSpan: clamp(
              start.colSpan + deltaCol,
              1,
              grid.columns - start.col,
            ),
            rowSpan: clamp(
              start.rowSpan + deltaRow,
              1,
              grid.rows - start.row,
            ),
          };

    const current = visiblePlacements.find(
      (item) => item.spaceId === start.spaceId,
    );
    if (
      current &&
      current.col === candidate.col &&
      current.row === candidate.row &&
      current.colSpan === candidate.colSpan &&
      current.rowSpan === candidate.rowSpan
    ) {
      return;
    }
    if (!isFree(candidate, placements, start.spaceId)) return;

    setPreview(
      placements.map((item) =>
        item.spaceId === start.spaceId ? candidate : item,
      ),
    );
  };

  const finishInteraction = (
    event: ReactPointerEvent<HTMLDivElement>,
    cancelled: boolean,
  ) => {
    if (!interaction || event.pointerId !== interaction.pointerId) return;
    if (containerRef.current?.hasPointerCapture(event.pointerId)) {
      containerRef.current.releasePointerCapture(event.pointerId);
    }

    if (!cancelled) {
      if (interaction.kind === "create") {
        const rect = rectFromCells(interaction.origin, interaction.current);
        if (isFree(rect, placements)) {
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

  const handleTileKeyDown = (
    event: KeyboardEvent<HTMLDivElement>,
    placement: SpacePlacementDto,
  ) => {
    const delta = MOVES[event.key];
    if (!delta) return;
    event.preventDefault();
    event.stopPropagation();
    onSelect(placement.spaceId);

    const next: SpacePlacementDto = event.shiftKey
      ? {
          ...placement,
          colSpan: clamp(
            placement.colSpan + delta[0],
            1,
            grid.columns - placement.col,
          ),
          rowSpan: clamp(
            placement.rowSpan + delta[1],
            1,
            grid.rows - placement.row,
          ),
        }
      : {
          ...placement,
          col: clamp(
            placement.col + delta[0],
            0,
            grid.columns - placement.colSpan,
          ),
          row: clamp(
            placement.row + delta[1],
            0,
            grid.rows - placement.rowSpan,
          ),
        };

    if (
      next.col === placement.col &&
      next.row === placement.row &&
      next.colSpan === placement.colSpan &&
      next.rowSpan === placement.rowSpan
    ) {
      return;
    }
    if (!isFree(next, placements, placement.spaceId)) return;
    onCommit(
      placements.map((item) =>
        item.spaceId === placement.spaceId ? next : item,
      ),
    );
  };

  const draftStyle = draft
    ? {
        left: `${(draft.col / grid.columns) * 100}%`,
        top: `${(draft.row / grid.rows) * 100}%`,
        width: `${(draft.colSpan / grid.columns) * 100}%`,
        height: `${(draft.rowSpan / grid.rows) * 100}%`,
      }
    : null;

  return (
    <div
      ref={containerRef}
      className="relative w-full touch-none select-none overflow-hidden rounded-xl border border-line bg-surface-soft"
      style={{ aspectRatio: `${grid.columns} / ${grid.rows}` }}
      onPointerMove={handlePointerMove}
      onPointerUp={(event) => finishInteraction(event, false)}
      onPointerCancel={(event) => finishInteraction(event, true)}
    >
      <div
        className="absolute inset-0 grid cursor-crosshair"
        style={gridTemplate}
        onPointerDown={beginCreate}
      >
        {Array.from({ length: grid.columns * grid.rows }, (_, index) => (
          <div
            key={index}
            className="border-b border-r border-line/60 bg-surface-soft"
          />
        ))}
      </div>

      <div className="pointer-events-none absolute inset-0 grid" style={gridTemplate}>
        {visiblePlacements.map((placement) => {
          const space = spaceById.get(placement.spaceId);
          if (!space) return null;
          const selected = placement.spaceId === selectedSpaceId;
          const count = sessionCounts[placement.spaceId] ?? 0;
          const canShowAssignments = showAssignments && count > 0;

          return (
            <div
              key={placement.spaceId}
              role="button"
              tabIndex={0}
              aria-pressed={selected}
              aria-label={`${space.name || space.id}, columna ${placement.col + 1}, fila ${placement.row + 1}, ${placement.colSpan} por ${placement.rowSpan} celdas. Flechas para mover, Mayús+flechas para redimensionar.`}
              className={cx(
                "pointer-events-auto relative grid cursor-move content-start gap-0.5 overflow-hidden rounded-lg border px-2 py-1.5 text-left transition-colors focus:outline-none focus-visible:ring-2 focus-visible:ring-brand-600",
                selected
                  ? "border-brand-600 bg-brand-50"
                  : "border-line-strong bg-surface hover:border-brand-600",
              )}
              style={{
                gridColumn: `${placement.col + 1} / span ${placement.colSpan}`,
                gridRow: `${placement.row + 1} / span ${placement.rowSpan}`,
              }}
              onPointerDown={(event) => beginMove(event, placement)}
              onKeyDown={(event) => handleTileKeyDown(event, placement)}
            >
              <span
                className={cx(
                  "truncate text-xs font-semibold",
                  selected ? "text-brand-800" : "text-ink",
                  canShowAssignments && "pr-6",
                )}
              >
                {space.name || space.id}
              </span>
              <span className="truncate text-[10px] text-ink-faint">
                {space.capacity} pers. · {spaceKindLabel(space.kind)}
              </span>
              {canShowAssignments ? (
                <span className="absolute right-1.5 top-1.5 grid size-5 place-items-center rounded-full bg-brand-700 text-[10px] font-semibold text-white">
                  {count}
                </span>
              ) : null}
              {selected && interaction?.kind !== "create" ? (
                <span
                  aria-hidden="true"
                  title="Redimensionar"
                  className="absolute bottom-0 right-0 size-3.5 cursor-nwse-resize rounded-tl-md bg-brand-600"
                  onPointerDown={(event) => beginResize(event, placement)}
                />
              ) : null}
            </div>
          );
        })}
      </div>

      {draftStyle ? (
        <div
          className="pointer-events-none absolute z-10 rounded-lg border border-dashed border-brand-600 bg-brand-50/60"
          style={draftStyle}
        />
      ) : null}
    </div>
  );
}
