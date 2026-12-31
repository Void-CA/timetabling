import { useState } from "react";
import { ArrowRight, Plus } from "lucide-react";
import { navigate } from "../../../app/routes";
import { spaceKindLabel } from "../../../workspace/spaceKinds";
import type { SpaceKind } from "../../../workspace/types";
import { useWorkspace } from "../../../workspace/WorkspaceContext";
import { Button } from "../../../ui/Button";
import { panelClass } from "../../../ui/Panel";
import { cx } from "../../../ui/cx";
import { DatasetImportCard } from "../components/DatasetImportCard";

interface ResourcesStepProps {
  onNext: () => void;
  onBack: () => void;
}

export function ResourcesStep({ onNext, onBack }: ResourcesStepProps) {
  const { workspace } = useWorkspace();
  const [showTeacherImport, setShowTeacherImport] = useState(
    () => (workspace?.parameters.institution.teachers.length ?? 0) === 0,
  );
  const [showSpaceImport, setShowSpaceImport] = useState(
    () => (workspace?.parameters.institution.spaces.length ?? 0) === 0,
  );

  if (!workspace) return null;
  const { institution } = workspace.parameters;

  const areaName = (id: string) =>
    institution.areas.find((area) => area.id === id)?.name ?? id;
  const availableKinds = new Set(institution.spaces.map((space) => space.kind));
  const missingKinds = new Map<SpaceKind, string[]>();
  for (const subject of institution.subjects) {
    if (!availableKinds.has(subject.requiredKind)) {
      const list = missingKinds.get(subject.requiredKind) ?? [];
      if (!list.includes(subject.name)) list.push(subject.name);
      missingKinds.set(subject.requiredKind, list);
    }
  }

  const ready = institution.teachers.length > 0 && institution.spaces.length > 0;

  return (
    <div className="grid gap-5">
      <section className={cx(panelClass, "grid min-w-0 gap-5 p-5 sm:p-6")}>
        <div className="grid gap-1">
          <h3 className="text-base font-semibold tracking-tight text-ink">
            Docentes y espacios
          </h3>
          <p className="text-xs leading-relaxed text-ink-muted">
            Cargá quién puede dictar las materias y en qué aulas o talleres se pueden ubicar.
            La disponibilidad es opcional: sin datos, el recurso está disponible en toda la semana.
          </p>
        </div>

        <div className="grid gap-4 lg:grid-cols-2">
          <section className="grid content-start gap-3 rounded-xl border border-line bg-surface-soft p-4">
            <div className="flex flex-wrap items-start justify-between gap-2">
              <div className="grid gap-0.5">
                <h4 className="text-sm font-semibold text-ink">Docentes</h4>
                <p className="text-xs text-ink-faint">
                  {institution.teachers.length} docente
                  {institution.teachers.length === 1 ? "" : "s"}
                </p>
              </div>
              <div className="flex flex-wrap gap-2">
                <Button
                  variant="outline"
                  size="sm"
                  onClick={() => setShowTeacherImport((value) => !value)}
                >
                  <Plus className="size-3.5" aria-hidden="true" />
                  Importar planilla
                </Button>
                <Button
                  variant="ghost"
                  size="sm"
                  onClick={() => navigate({ page: "config", tab: "teachers" })}
                >
                  Editar
                </Button>
              </div>
            </div>

            {showTeacherImport ? <DatasetImportCard datasetId="teachers" /> : null}

            {institution.teachers.length === 0 ? (
              <p className="rounded-lg border border-dashed border-line bg-surface px-3 py-4 text-xs text-ink-faint">
                Todavía no hay docentes cargados.
              </p>
            ) : (
              <ul className="grid max-h-64 gap-1.5 overflow-y-auto pr-1">
                {institution.teachers.map((teacher) => (
                  <li
                    key={teacher.id}
                    className="grid gap-0.5 rounded-lg border border-line bg-surface px-3 py-2 text-xs"
                  >
                    <span className="flex flex-wrap items-center justify-between gap-2">
                      <strong className="font-semibold text-ink">{teacher.name}</strong>
                      <span className="text-[11px] text-ink-faint">
                        {teacher.areas.map(areaName).join(", ") || "sin áreas"}
                      </span>
                    </span>
                    <span className="text-[11px] text-ink-faint">
                      {teacher.availability === null
                        ? "Disponibilidad: sin restricción"
                        : `Disponibilidad: ${teacher.availability.length} ventana${
                            teacher.availability.length === 1 ? "" : "s"
                          }`}
                      {teacher.maxWeeklyPeriods !== null
                        ? ` · tope ${teacher.maxWeeklyPeriods} períodos`
                        : ""}
                    </span>
                  </li>
                ))}
              </ul>
            )}
          </section>

          <section className="grid content-start gap-3 rounded-xl border border-line bg-surface-soft p-4">
            <div className="flex flex-wrap items-start justify-between gap-2">
              <div className="grid gap-0.5">
                <h4 className="text-sm font-semibold text-ink">Espacios</h4>
                <p className="text-xs text-ink-faint">
                  {institution.spaces.length} espacio
                  {institution.spaces.length === 1 ? "" : "s"}
                </p>
              </div>
              <div className="flex flex-wrap gap-2">
                <Button
                  variant="outline"
                  size="sm"
                  onClick={() => setShowSpaceImport((value) => !value)}
                >
                  <Plus className="size-3.5" aria-hidden="true" />
                  Importar planilla
                </Button>
                <Button
                  variant="ghost"
                  size="sm"
                  onClick={() => navigate({ page: "config", tab: "spaces" })}
                >
                  Editar
                </Button>
              </div>
            </div>

            {showSpaceImport ? <DatasetImportCard datasetId="spaces" /> : null}

            {institution.spaces.length === 0 ? (
              <p className="rounded-lg border border-dashed border-line bg-surface px-3 py-4 text-xs text-ink-faint">
                Todavía no hay espacios cargados.
              </p>
            ) : (
              <ul className="grid max-h-64 gap-1.5 overflow-y-auto pr-1">
                {institution.spaces.map((space) => (
                  <li
                    key={space.id}
                    className="grid gap-0.5 rounded-lg border border-line bg-surface px-3 py-2 text-xs"
                  >
                    <span className="flex flex-wrap items-center justify-between gap-2">
                      <strong className="font-semibold text-ink">{space.name}</strong>
                      <span className="text-[11px] text-ink-faint">
                        {space.capacity} personas · {spaceKindLabel(space.kind)}
                      </span>
                    </span>
                    <span className="text-[11px] text-ink-faint">
                      {space.availability === null
                        ? "Disponibilidad: sin restricción"
                        : `Disponibilidad: ${space.availability.length} ventana${
                            space.availability.length === 1 ? "" : "s"
                          }`}
                    </span>
                  </li>
                ))}
              </ul>
            )}
          </section>
        </div>

        <details className="rounded-xl border border-line bg-surface p-3">
          <summary className="cursor-pointer text-xs font-semibold text-ink-muted">
            Importar disponibilidad (opcional)
          </summary>
          <div className="mt-3 grid gap-2">
            <p className="text-xs leading-relaxed text-ink-muted">
              Si tenés la disponibilidad de docentes o espacios en una planilla, podés cargarla
              acá. Sin disponibilidad declarada, el recurso se considera libre toda la semana.
            </p>
            <DatasetImportCard datasetId="availability" />
          </div>
        </details>

        <div className="grid gap-2 rounded-xl border border-line bg-surface-soft p-4">
          <h4 className="text-sm font-semibold text-ink">Chequeo rápido</h4>
          <ul className="m-0 grid gap-1 text-xs text-ink-muted">
            {institution.teachers.length === 0 ? (
              <li className="text-warning">Falta cargar al menos un docente.</li>
            ) : null}
            {institution.spaces.length === 0 ? (
              <li className="text-warning">Falta cargar al menos un espacio.</li>
            ) : null}
            {institution.teachers.some((teacher) => teacher.areas.length === 0) ? (
              <li className="text-warning">
                Hay docentes sin áreas habilitadas: no van a poder dictar ninguna materia.
              </li>
            ) : null}
            {Array.from(missingKinds.entries()).map(([kind, subjects]) => (
              <li key={kind} className="text-warning">
                No hay espacios de tipo «{spaceKindLabel(kind)}» requeridos por:{" "}
                {subjects.join(", ")}.
              </li>
            ))}
            {ready && missingKinds.size === 0 ? (
              <li className="text-brand-800">
                Recursos mínimos listos: {institution.teachers.length} docentes y{" "}
                {institution.spaces.length} espacios.
              </li>
            ) : null}
          </ul>
        </div>

        <div className="flex flex-wrap items-center justify-between gap-3 border-t border-line pt-4">
          <Button variant="outline" size="md" onClick={onBack}>
            Anterior
          </Button>
          <div className="flex flex-wrap items-center gap-3">
            {!ready ? (
              <span className="text-xs text-ink-faint">
                Cargá al menos un docente y un espacio para continuar.
              </span>
            ) : null}
            <Button variant="primary" size="md" disabled={!ready} onClick={onNext}>
              Continuar a grupos
              <ArrowRight className="size-4" aria-hidden="true" />
            </Button>
          </div>
        </div>
      </section>
    </div>
  );
}
