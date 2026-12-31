import { useState } from "react";
import { Plus, Trash2 } from "lucide-react";
import { cx } from "../../ui/cx";
import { PageHeading } from "../../ui/PageHeading";
import { panelClass } from "../../ui/Panel";
import { SectionHeading } from "../../ui/SectionHeading";
import { Badge } from "../../ui/Badge";
import { Button } from "../../ui/Button";
import { ConfirmButton } from "../../ui/ConfirmButton";
import { NumberInput } from "../../ui/NumberInput";
import { EmptyState } from "../../ui/EmptyState";
import {
  Field,
  fieldGridClass,
  inputClass,
} from "../../ui/Field";
import { AvailabilityEditor } from "../resources/components/AvailabilityEditor";
import {
  nextId,
  percent,
  groupLabel,
  splitList,
  weekdayLabel,
  WEEKDAYS,
} from "../../workspace/format";
import type {
  SpaceDto,
  SpacePlacementDto,
  SpatialCanvasDto,
  SpatialLayoutDto,
} from "../../workspace/types";
import { useWorkspace } from "../../workspace/WorkspaceContext";
import { SpaceCanvas, type CreateRect } from "./components/SpaceCanvas";

const DEFAULT_CANVAS: SpatialCanvasDto = { width: 1000, height: 700 };
const DEFAULT_ZONE = { width: 160, height: 96 };
const ZONE_GAP = 20;
const CANVAS_MARGIN = 40;

function nextSpaceName(spaces: SpaceDto[]): string {
  let index = spaces.length + 1;
  while (spaces.some((space) => space.name === `Espacio ${index}`)) index += 1;
  return `Espacio ${index}`;
}

function overlaps(
  a: { x: number; y: number; width: number; height: number },
  b: { x: number; y: number; width: number; height: number },
): boolean {
  return (
    a.x < b.x + b.width &&
    a.x + a.width > b.x &&
    a.y < b.y + b.height &&
    a.y + a.height > b.y
  );
}

function findFreePlacement(
  placements: SpacePlacementDto[],
  canvas: SpatialCanvasDto,
): { x: number; y: number; width: number; height: number } {
  const columns = Math.max(
    1,
    Math.floor(
      (canvas.width - CANVAS_MARGIN * 2 + ZONE_GAP) /
        (DEFAULT_ZONE.width + ZONE_GAP),
    ),
  );
  const rows = Math.max(
    1,
    Math.floor(
      (canvas.height - CANVAS_MARGIN * 2 + ZONE_GAP) /
        (DEFAULT_ZONE.height + ZONE_GAP),
    ),
  );

  for (let row = 0; row < rows; row += 1) {
    for (let column = 0; column < columns; column += 1) {
      const candidate = {
        x: CANVAS_MARGIN + column * (DEFAULT_ZONE.width + ZONE_GAP),
        y: CANVAS_MARGIN + row * (DEFAULT_ZONE.height + ZONE_GAP),
        width: DEFAULT_ZONE.width,
        height: DEFAULT_ZONE.height,
      };
      if (!placements.some((placement) => overlaps(candidate, placement))) {
        return candidate;
      }
    }
  }

  const width = Math.min(DEFAULT_ZONE.width, canvas.width);
  const height = Math.min(DEFAULT_ZONE.height, canvas.height);
  const offset = (placements.length % 8) * 24;
  return {
    x: Math.max(0, Math.min(CANVAS_MARGIN + offset, canvas.width - width)),
    y: Math.max(0, Math.min(CANVAS_MARGIN + offset, canvas.height - height)),
    width,
    height,
  };
}

export function SpacesView() {
  const {
    workspace,
    updateInstitution,
    updateSpatialLayout,
  } = useWorkspace();
  const [selectedSpaceId, setSelectedSpaceId] = useState<string | null>(null);
  const [showAssignments, setShowAssignments] = useState(true);

  if (!workspace) return null;

  const { institution } = workspace.parameters;
  const layout: SpatialLayoutDto = workspace.parameters.spatialLayout ?? {
    canvas: DEFAULT_CANVAS,
    placements: [],
  };
  const { canvas } = layout;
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
    tags: ["aula"],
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

  const createSpaceInRect = (rect: CreateRect) => {
    const space = createSpace();
    updateInstitution({
      ...institution,
      spaces: [...institution.spaces, space],
    });
    setLayout({
      canvas,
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
      canvas,
      placements: placements.filter((placement) => placement.spaceId !== spaceId),
    });
    if (selectedSpaceId === spaceId) setSelectedSpaceId(null);
  };

  const commitPlacements = (nextPlacements: SpacePlacementDto[]) => {
    setLayout({ canvas, placements: nextPlacements });
  };

  const updatePlacement = (spaceId: string, patch: Partial<SpacePlacementDto>) => {
    setLayout({
      canvas,
      placements: placements.map((placement) =>
        placement.spaceId === spaceId ? { ...placement, ...patch } : placement,
      ),
    });
  };

  const placeSpace = (spaceId: string) => {
    if (placedIds.has(spaceId)) return;
    const spot = findFreePlacement(placements, canvas);
    setLayout({
      canvas,
      placements: [...placements, { spaceId, ...spot }],
    });
  };

  const removePlacement = (spaceId: string) => {
    setLayout({
      canvas,
      placements: placements.filter((placement) => placement.spaceId !== spaceId),
    });
  };

  return (
    <section className="grid gap-5">
      <PageHeading
        eyebrow="03 · Espacios"
        title="Espacios"
        description="Organización espacial aproximada: ubicá los espacios en el plano y revisá qué tienen asignado."
      />

      <div className="grid items-start gap-5 xl:grid-cols-[minmax(0,1fr)_360px]">
        <section className={cx(panelClass, "grid min-w-0 gap-3 p-4 sm:p-5")}>
          <div className="flex flex-wrap items-start justify-between gap-3">
            <SectionHeading
              title="Plano espacial"
              meta={`${placements.length}/${institution.spaces.length} ubicados`}
            />
            <Button
              variant={showAssignments ? "primary" : "outline"}
              size="sm"
              onClick={() => setShowAssignments((value) => !value)}
            >
              {showAssignments ? "Ocultar asignaciones" : "Ver asignaciones"}
            </Button>
          </div>

          {institution.spaces.length === 0 ? (
            <EmptyState className="min-h-80">
              Todavía no hay espacios. Creá uno desde el panel lateral o arrastrá un
              rectángulo sobre el plano.
            </EmptyState>
          ) : (
            <SpaceCanvas
              canvas={canvas}
              placements={placements}
              spaces={institution.spaces}
              selectedSpaceId={selectedSpaceId}
              sessionCounts={sessionCounts}
              showAssignments={showAssignments}
              onSelect={setSelectedSpaceId}
              onCommit={commitPlacements}
              onCreate={createSpaceInRect}
            />
          )}

          <p className="text-xs leading-relaxed text-ink-faint">
            Arrastrá sobre el vacío para crear un espacio nuevo, arrastrá una zona para
            moverla y usá la esquina inferior derecha para redimensionarla. La grilla
            ajusta a 10 unidades.
          </p>
        </section>

        <aside className="grid min-w-0 content-start gap-5">
          <section className={cx(panelClass, "grid gap-3 p-4")}>
            <SectionHeading
              title="Espacios"
              meta={`${institution.spaces.length} en total`}
            />
            <Button variant="soft" size="sm" className="w-full" onClick={addUnplacedSpace}>
              <Plus className="size-3.5" aria-hidden="true" />
              Nuevo espacio
            </Button>

            {institution.spaces.length === 0 ? (
              <p className="px-1 text-xs text-ink-faint">
                Sin espacios cargados. También podés importarlos desde Académico.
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
                        {space.capacity} pers.
                        {space.tags.length ? ` · ${space.tags.join(", ")}` : ""}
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

              <Field label="Tags / características">
                <input
                  className={inputClass}
                  placeholder="aula, proyector, lab"
                  value={selectedSpace.tags.join(", ")}
                  onChange={(event) =>
                    updateSpace(selectedSpace.id, {
                      tags: splitList(event.target.value),
                    })
                  }
                />
              </Field>

              {selectedPlacement ? (
                <div className="grid gap-2">
                  <div className="grid grid-cols-4 gap-2">
                    <Field label="X">
                      <NumberInput
                        className={inputClass}
                        min={0}
                        max={Math.max(canvas.width - selectedPlacement.width, 0)}
                        value={selectedPlacement.x}
                        onValueChange={(x) => updatePlacement(selectedSpace.id, { x })}
                      />
                    </Field>
                    <Field label="Y">
                      <NumberInput
                        className={inputClass}
                        min={0}
                        max={Math.max(canvas.height - selectedPlacement.height, 0)}
                        value={selectedPlacement.y}
                        onValueChange={(y) => updatePlacement(selectedSpace.id, { y })}
                      />
                    </Field>
                    <Field label="Ancho">
                      <NumberInput
                        className={inputClass}
                        min={40}
                        max={Math.max(canvas.width - selectedPlacement.x, 40)}
                        value={selectedPlacement.width}
                        onValueChange={(width) =>
                          updatePlacement(selectedSpace.id, { width })
                        }
                      />
                    </Field>
                    <Field label="Alto">
                      <NumberInput
                        className={inputClass}
                        min={40}
                        max={Math.max(canvas.height - selectedPlacement.y, 40)}
                        value={selectedPlacement.height}
                        onValueChange={(height) =>
                          updatePlacement(selectedSpace.id, { height })
                        }
                      />
                    </Field>
                  </div>
                  <Button
                    variant="outline"
                    size="sm"
                    onClick={() => removePlacement(selectedSpace.id)}
                  >
                    Quitar del plano
                  </Button>
                </div>
              ) : (
                <Button
                  variant="soft"
                  size="sm"
                  onClick={() => placeSpace(selectedSpace.id)}
                >
                  Ubicar en el plano
                </Button>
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
    </section>
  );
}
