import { useState } from "react";
import { Plus, Trash2 } from "lucide-react";
import { cx } from "../../ui/cx";
import { panelClass } from "../../ui/Panel";
import { SectionHeading } from "../../ui/SectionHeading";
import { Badge } from "../../ui/Badge";
import { Button } from "../../ui/Button";
import { ConfirmButton } from "../../ui/ConfirmButton";
import { NumberInput } from "../../ui/NumberInput";
import {
  Field,
  fieldGridClass,
  inputClass,
  selectClass,
} from "../../ui/Field";
import { AvailabilityEditor } from "../resources/components/AvailabilityEditor";
import {
  nextId,
  percent,
  groupLabel,
  weekdayLabel,
  WEEKDAYS,
} from "../../workspace/format";
import { SPACE_KINDS, spaceKindLabel } from "../../workspace/spaceKinds";
import type {
  SpaceDto,
  SpacePlacementDto,
  SpatialGridDto,
  SpatialLayoutDto,
} from "../../workspace/types";
import { useWorkspace } from "../../workspace/WorkspaceContext";
import { DatasetImportCard } from "../offer/components/DatasetImportCard";
import { SpaceGrid, type GridRect } from "./components/SpaceGrid";

const DEFAULT_GRID: SpatialGridDto = { columns: 12, rows: 8 };
const MIN_GRID_SIDE = 1;
const MAX_GRID_SIDE = 50;

function nextSpaceName(spaces: SpaceDto[]): string {
  let index = spaces.length + 1;
  while (spaces.some((space) => space.name === `Espacio ${index}`)) index += 1;
  return `Espacio ${index}`;
}

function overlaps(a: GridRect, b: GridRect): boolean {
  return (
    a.col < b.col + b.colSpan &&
    a.col + a.colSpan > b.col &&
    a.row < b.row + b.rowSpan &&
    a.row + a.rowSpan > b.row
  );
}

function findFreeCell(
  placements: SpacePlacementDto[],
  grid: SpatialGridDto,
): { col: number; row: number } | null {
  for (let row = 0; row < grid.rows; row += 1) {
    for (let col = 0; col < grid.columns; col += 1) {
      const candidate: GridRect = { col, row, colSpan: 1, rowSpan: 1 };
      if (!placements.some((placement) => overlaps(candidate, placement))) {
        return { col, row };
      }
    }
  }
  return null;
}

export function SpacesView() {
  const {
    workspace,
    updateInstitution,
    updateSpatialLayout,
  } = useWorkspace();
  const [selectedSpaceId, setSelectedSpaceId] = useState<string | null>(null);
  const [showAssignments, setShowAssignments] = useState(true);
  const [showImport, setShowImport] = useState(false);
  const [placementRevision, setPlacementRevision] = useState(0);

  if (!workspace) return null;

  const { institution } = workspace.parameters;
  const layout: SpatialLayoutDto = workspace.parameters.spatialLayout ?? {
    grid: DEFAULT_GRID,
    placements: [],
  };
  const { grid } = layout;
  const placements = layout.placements.filter((placement) =>
    institution.spaces.some((space) => space.id === placement.spaceId),
  );
  const placedIds = new Set(placements.map((placement) => placement.spaceId));
  const unplacedSpaces = institution.spaces.filter((space) => !placedIds.has(space.id));
  const selectedSpace =
    institution.spaces.find((space) => space.id === selectedSpaceId) ?? null;
  const selectedPlacement = selectedSpace
    ? placements.find((placement) => placement.spaceId === selectedSpace.id) ?? null
    : null;
  const requiredColumns = Math.max(
    MIN_GRID_SIDE,
    ...placements.map((placement) => placement.col + placement.colSpan),
  );
  const requiredRows = Math.max(
    MIN_GRID_SIDE,
    ...placements.map((placement) => placement.row + placement.rowSpan),
  );
  const freeCell = findFreeCell(placements, grid);

  const sessionCounts: Record<string, number> = {};
  for (const entry of workspace.results.schedule) {
    sessionCounts[entry.spaceId] = (sessionCounts[entry.spaceId] ?? 0) + 1;
  }

  const spaceSessions = selectedSpace
    ? workspace.results.schedule
        .filter((entry) => entry.spaceId === selectedSpace.id)
        .sort((left, right) => {
          const dayDelta =
            WEEKDAYS.findIndex((day) => day.value === left.weekday) -
            WEEKDAYS.findIndex((day) => day.value === right.weekday);
          return dayDelta !== 0 ? dayDelta : left.start.localeCompare(right.start);
        })
    : [];
  const utilization = selectedSpace
    ? workspace.results.evaluation.spaceUtilization.find(
        (item) => item.spaceId === selectedSpace.id,
      )
    : null;

  const setLayout = (next: SpatialLayoutDto) => {
    updateSpatialLayout(next);
  };

  const createSpace = (): SpaceDto => ({
    id: nextId(institution.spaces, "espacio"),
    name: nextSpaceName(institution.spaces),
    capacity: 30,
    kind: "aula",
    availability: null,
  });

  const addUnplacedSpace = () => {
    const space = createSpace();
    updateInstitution({
      ...institution,
      spaces: [...institution.spaces, space],
    });
    setSelectedSpaceId(space.id);
  };

  const createSpaceInRect = (rect: GridRect) => {
    const space = createSpace();
    updateInstitution({
      ...institution,
      spaces: [...institution.spaces, space],
    });
    setLayout({
      grid,
      placements: [...placements, { spaceId: space.id, ...rect }],
    });
    setSelectedSpaceId(space.id);
  };

  const updateSpace = (spaceId: string, patch: Partial<SpaceDto>) => {
    updateInstitution({
      ...institution,
      spaces: institution.spaces.map((space) =>
        space.id === spaceId ? { ...space, ...patch } : space,
      ),
    });
  };

  const deleteSpace = (spaceId: string) => {
    updateInstitution({
      ...institution,
      spaces: institution.spaces.filter((space) => space.id !== spaceId),
    });
    setLayout({
      grid,
      placements: placements.filter((placement) => placement.spaceId !== spaceId),
    });
    if (selectedSpaceId === spaceId) setSelectedSpaceId(null);
  };

  const commitPlacements = (nextPlacements: SpacePlacementDto[]) => {
    setLayout({ grid, placements: nextPlacements });
  };

  const updatePlacement = (spaceId: string, patch: Partial<SpacePlacementDto>) => {
    const current = placements.find((placement) => placement.spaceId === spaceId);
    if (!current) return;
    const candidate: SpacePlacementDto = {
      ...current,
      ...patch,
      col: Math.max(0, Math.round(patch.col ?? current.col)),
      row: Math.max(0, Math.round(patch.row ?? current.row)),
      colSpan: Math.max(1, Math.round(patch.colSpan ?? current.colSpan)),
      rowSpan: Math.max(1, Math.round(patch.rowSpan ?? current.rowSpan)),
    };
    if (
      candidate.col + candidate.colSpan > grid.columns ||
      candidate.row + candidate.rowSpan > grid.rows ||
      placements.some(
        (placement) =>
          placement.spaceId !== spaceId && overlaps(candidate, placement),
      )
    ) {
      setPlacementRevision((value) => value + 1);
      return;
    }
    setLayout({
      grid,
      placements: placements.map((placement) =>
        placement.spaceId === spaceId ? candidate : placement,
      ),
    });
  };

  const updateGrid = (patch: Partial<SpatialGridDto>) => {
    const columns = Math.min(
      Math.max(patch.columns ?? grid.columns, requiredColumns),
      MAX_GRID_SIDE,
    );
    const rows = Math.min(
      Math.max(patch.rows ?? grid.rows, requiredRows),
      MAX_GRID_SIDE,
    );
    if (columns === grid.columns && rows === grid.rows) return;
    setLayout({ grid: { columns, rows }, placements });
  };

  const placeSpace = (spaceId: string) => {
    if (placedIds.has(spaceId) || !freeCell) return;
    setLayout({
      grid,
      placements: [
        ...placements,
        {
          spaceId,
          col: freeCell.col,
          row: freeCell.row,
          colSpan: 1,
          rowSpan: 1,
        },
      ],
    });
  };

  const removePlacement = (spaceId: string) => {
    setLayout({
      grid,
      placements: placements.filter((placement) => placement.spaceId !== spaceId),
    });
  };

  return (
      <div className="grid items-start gap-5 xl:grid-cols-[minmax(0,1fr)_360px]">
        <section className={cx(panelClass, "grid min-w-0 gap-3 p-4 sm:p-5")}>
          <div className="flex flex-wrap items-end justify-between gap-3">
            <SectionHeading
              title="Plano espacial"
              meta={`${placements.length}/${institution.spaces.length} espacios ubicados · ${grid.columns}×${grid.rows} celdas`}
            />
            <div className="flex flex-wrap items-end gap-3">
              <Field label="Columnas">
                <div className="w-16">
                  <NumberInput
                    className={inputClass}
                    min={requiredColumns}
                    max={MAX_GRID_SIDE}
                    value={grid.columns}
                    onValueChange={(columns) => updateGrid({ columns })}
                  />
                </div>
              </Field>
              <Field label="Filas">
                <div className="w-16">
                  <NumberInput
                    className={inputClass}
                    min={requiredRows}
                    max={MAX_GRID_SIDE}
                    value={grid.rows}
                    onValueChange={(rows) => updateGrid({ rows })}
                  />
                </div>
              </Field>
              <Button
                variant={showAssignments ? "primary" : "outline"}
                size="sm"
                onClick={() => setShowAssignments((value) => !value)}
              >
                {showAssignments ? "Ocultar asignaciones" : "Ver asignaciones"}
              </Button>
            </div>
          </div>

          <SpaceGrid
            grid={grid}
            placements={placements}
            spaces={institution.spaces}
            selectedSpaceId={selectedSpaceId}
            sessionCounts={sessionCounts}
            showAssignments={showAssignments}
            onSelect={setSelectedSpaceId}
            onCommit={commitPlacements}
            onCreate={createSpaceInRect}
          />

          <p className="text-xs leading-relaxed text-ink-faint">
            La grilla es solo una representación visual: cada celda es una unidad sin
            medida física. Hacé clic o arrastrá sobre celdas libres para crear un
            espacio, arrastrá una ficha para moverla y usá la esquina inferior derecha
            para redimensionarla. Con teclado, las flechas mueven y Mayús+flechas
            redimensionan.
          </p>
        </section>

        <aside className="grid min-w-0 content-start gap-5">
          <section className={cx(panelClass, "grid gap-3 p-4")}>
            <SectionHeading
              title="Espacios"
              meta={`${institution.spaces.length} en total`}
            />
            <div className="grid grid-cols-2 gap-2">
              <Button variant="soft" size="sm" className="w-full" onClick={addUnplacedSpace}>
                <Plus className="size-3.5" aria-hidden="true" />
                Nuevo espacio
              </Button>
              <Button
                variant="outline"
                size="sm"
                className="w-full"
                onClick={() => setShowImport((value) => !value)}
              >
                {showImport ? "Ocultar importación" : "Importar"}
              </Button>
            </div>

            {showImport ? <DatasetImportCard datasetId="spaces" /> : null}

            {institution.spaces.length === 0 ? (
              <p className="px-1 text-xs text-ink-faint">
                Sin espacios cargados. Usá «Nuevo espacio» o importá una planilla.
              </p>
            ) : (
              <div className="grid max-h-56 gap-1 overflow-y-auto pr-1">
                {institution.spaces.map((space) => {
                  const active = space.id === selectedSpaceId;
                  const placed = placedIds.has(space.id);
                  return (
                    <button
                      key={space.id}
                      type="button"
                      className={cx(
                        "grid w-full cursor-pointer gap-0.5 rounded-lg border px-3 py-2 text-left text-[13px] transition-colors",
                        active
                          ? "border-brand-600 bg-brand-50 shadow-sm"
                          : "border-transparent text-ink-muted hover:border-line hover:bg-surface-soft",
                      )}
                      onClick={() => setSelectedSpaceId(space.id)}
                    >
                      <span className="flex items-center justify-between gap-2">
                        <strong
                          className={cx(
                            "truncate text-[13px] font-semibold",
                            active ? "text-brand-800" : "text-ink",
                          )}
                        >
                          {space.name || "Espacio sin nombre"}
                        </strong>
                        <Badge tone={placed ? "success" : "neutral"}>
                          {placed ? "En plano" : "Sin ubicar"}
                        </Badge>
                      </span>
                      <span
                        className={cx(
                          "truncate text-xs",
                          active ? "text-brand-700" : "text-ink-faint",
                        )}
                      >
                        {space.capacity} pers. · {spaceKindLabel(space.kind)}
                      </span>
                    </button>
                  );
                })}
              </div>
            )}
          </section>

          {selectedSpace ? (
            <section className={cx(panelClass, "grid gap-4 p-4")}>
              <div className="flex flex-wrap items-start justify-between gap-2">
                <SectionHeading
                  title={selectedSpace.name || "Espacio sin nombre"}
                  meta={selectedPlacement ? "en plano" : "sin ubicar"}
                />
                <ConfirmButton
                  variant="danger"
                  size="sm"
                  onConfirm={() => deleteSpace(selectedSpace.id)}
                  confirmTitle="Eliminar espacio"
                  confirmMessage={`Se eliminará el espacio "${selectedSpace.name}" y su ubicación en el plano. Las sesiones y asignaciones que lo referencian quedarán inconsistentes.`}
                  confirmLabel="Eliminar espacio"
                >
                  <Trash2 className="size-3.5" aria-hidden="true" />
                  Eliminar
                </ConfirmButton>
              </div>

              <div className={fieldGridClass}>
                <Field label="Nombre">
                  <input
                    className={inputClass}
                    value={selectedSpace.name}
                    onChange={(event) =>
                      updateSpace(selectedSpace.id, { name: event.target.value })
                    }
                  />
                </Field>
                <Field label="Capacidad">
                  <NumberInput
                    className={inputClass}
                    min={1}
                    value={selectedSpace.capacity}
                    onValueChange={(capacity) => updateSpace(selectedSpace.id, { capacity })}
                  />
                </Field>
              </div>

              <Field label="Tipo de espacio">
                <select
                  className={selectClass}
                  value={selectedSpace.kind}
                  onChange={(event) =>
                    updateSpace(selectedSpace.id, {
                      kind: event.target.value as SpaceDto["kind"],
                    })
                  }
                >
                  {SPACE_KINDS.map((kind) => (
                    <option key={kind.value} value={kind.value}>
                      {kind.label}
                    </option>
                  ))}
                </select>
              </Field>

              {selectedPlacement ? (
                <div className="grid gap-2">
                  <div className="grid grid-cols-4 gap-2">
                    <Field label="Columna">
                      <NumberInput
                        key={`col-${selectedPlacement.spaceId}-${placementRevision}`}
                        className={inputClass}
                        min={0}
                        max={Math.max(grid.columns - selectedPlacement.colSpan, 0)}
                        value={selectedPlacement.col}
                        onValueChange={(col) =>
                          updatePlacement(selectedSpace.id, { col })
                        }
                      />
                    </Field>
                    <Field label="Fila">
                      <NumberInput
                        key={`row-${selectedPlacement.spaceId}-${placementRevision}`}
                        className={inputClass}
                        min={0}
                        max={Math.max(grid.rows - selectedPlacement.rowSpan, 0)}
                        value={selectedPlacement.row}
                        onValueChange={(row) =>
                          updatePlacement(selectedSpace.id, { row })
                        }
                      />
                    </Field>
                    <Field label="Ancho">
                      <NumberInput
                        key={`col-span-${selectedPlacement.spaceId}-${placementRevision}`}
                        className={inputClass}
                        min={1}
                        max={Math.max(grid.columns - selectedPlacement.col, 1)}
                        value={selectedPlacement.colSpan}
                        onValueChange={(colSpan) =>
                          updatePlacement(selectedSpace.id, { colSpan })
                        }
                      />
                    </Field>
                    <Field label="Alto">
                      <NumberInput
                        key={`row-span-${selectedPlacement.spaceId}-${placementRevision}`}
                        className={inputClass}
                        min={1}
                        max={Math.max(grid.rows - selectedPlacement.row, 1)}
                        value={selectedPlacement.rowSpan}
                        onValueChange={(rowSpan) =>
                          updatePlacement(selectedSpace.id, { rowSpan })
                        }
                      />
                    </Field>
                  </div>
                  <p className="text-[11px] text-ink-faint">
                    Posición y tamaño en celdas (0 es la primera columna o fila).
                  </p>
                  <Button
                    variant="outline"
                    size="sm"
                    onClick={() => removePlacement(selectedSpace.id)}
                  >
                    Quitar del plano
                  </Button>
                </div>
              ) : (
                <div className="grid gap-1.5">
                  <Button
                    variant="soft"
                    size="sm"
                    disabled={!freeCell}
                    onClick={() => placeSpace(selectedSpace.id)}
                  >
                    Ubicar en el plano
                  </Button>
                  {!freeCell ? (
                    <p className="text-[11px] text-ink-faint">
                      No hay celdas libres; ampliá la grilla para ubicar más espacios.
                    </p>
                  ) : null}
                </div>
              )}

              <div className="grid gap-2 border-t border-line pt-3">
                <SectionHeading
                  level="subsection"
                  title="Disponibilidad"
                  meta={
                    selectedSpace.availability === null
                      ? "sin restricción"
                      : `${selectedSpace.availability.length} ventana${
                          selectedSpace.availability.length === 1 ? "" : "s"
                        }`
                  }
                />
                <AvailabilityEditor
                  windows={selectedSpace.availability}
                  onChange={(availability) =>
                    updateSpace(selectedSpace.id, { availability })
                  }
                />
              </div>

              <div className="grid gap-2 border-t border-line pt-3">
                <SectionHeading
                  level="subsection"
                  title="Asignaciones"
                  meta={
                    utilization
                      ? `${utilization.usedPeriods}/${utilization.availablePeriods} períodos · ${percent(utilization.ratio)}`
                      : `${spaceSessions.length} sesiones`
                  }
                />
                {spaceSessions.length === 0 ? (
                  <p className="text-xs text-ink-faint">
                    Sin sesiones asignadas en el plan semanal.
                  </p>
                ) : (
                  <ul className="grid max-h-64 gap-1.5 overflow-y-auto pr-1">
                    {spaceSessions.map((entry, index) => (
                      <li
                        key={`${entry.groupId}:${entry.sessionIndex}:${index}`}
                        className="grid gap-0.5 rounded-lg border border-line bg-surface-soft px-2.5 py-1.5 text-xs"
                      >
                        <span className="font-semibold text-ink">
                          {weekdayLabel(entry.weekday)} · {entry.start}
                          {entry.end ? `–${entry.end}` : ""}
                        </span>
                        <span className="truncate text-ink-muted">
                          {groupLabel(institution, entry.groupId)}
                        </span>
                      </li>
                    ))}
                  </ul>
                )}
              </div>
            </section>
          ) : (
            <p className="px-1 text-xs leading-relaxed text-ink-faint">
              Seleccioná un espacio en el plano o en la lista para editar sus datos,
              disponibilidad y asignaciones.
            </p>
          )}

          {unplacedSpaces.length > 0 && !selectedSpace ? (
            <p className="px-1 text-xs text-ink-faint">
              {unplacedSpaces.length} espacio{unplacedSpaces.length === 1 ? "" : "s"} sin
              ubicar en el plano.
            </p>
          ) : null}
        </aside>
      </div>
  );
}
