import { ArrowUpRight, Circle, CircleCheck } from "lucide-react";
import type { ReactNode } from "react";
import type { Route } from "../../app/routes";
import { percent, savedAtLabel, storageLabel } from "../../workspace/format";
import type { WorkspaceResponse } from "../../workspace/types";
import { cx } from "../../ui/cx";

interface OverviewBentoProps {
  workspace: WorkspaceResponse;
  lastSavedAt: Date | null;
  onNavigate: (route: Route) => void;
}

interface SetupStep {
  label: string;
  detail: string;
  done: boolean;
  route: Route;
}

const CARD =
  "group flex flex-col gap-2 rounded-2xl border bg-surface p-5 text-left shadow-card transition-all duration-150 hover:-translate-y-0.5 hover:border-brand-600 hover:shadow-raised";

function CardKicker({ children }: { children: ReactNode }) {
  return (
    <span className="flex items-center justify-between gap-2 text-[11px] font-semibold uppercase tracking-[0.12em] text-brand-600">
      <span>{children}</span>
      <ArrowUpRight
        className="size-4 text-ink-faint transition-colors group-hover:text-brand-700"
        aria-hidden="true"
      />
    </span>
  );
}

export function OverviewBento({ workspace, lastSavedAt, onNavigate }: OverviewBentoProps) {
  const { institution, plan } = workspace.parameters;
  const { validation, evaluation } = workspace.results;
  const calendar = institution.calendar;

  const activeDays = workspace.results.temporal.activeDays.length;
  const reservedCount = calendar.reserved.length;
  const scheduledSessions = evaluation.demand.scheduledSessions;
  const requiredSessions = evaluation.demand.requiredSessions;
  const teacherAlerts = evaluation.teacherLoads.filter(
    (load) => load.status !== "withinRecommended",
  ).length;
  const placementsCount = workspace.parameters.spatialLayout?.placements.length ?? 0;
  const teachersWithAreas = institution.teachers.filter((teacher) => teacher.areas.length > 0).length;
  const incidences =
    validation.violations.length + validation.modelErrors.length + validation.unplaced.length;

  const steps: SetupStep[] = [
    {
      label: "Datos institucionales",
      detail: `${institution.teachers.length} docentes · ${institution.spaces.length} espacios cargados desde plantillas`,
      done: institution.teachers.length > 0 && institution.spaces.length > 0,
      route: { page: "data" },
    },
    {
      label: "Calendario y jornada base",
      detail: `${activeDays} día${activeDays === 1 ? "" : "s"} activo${activeDays === 1 ? "" : "s"}`,
      done: activeDays > 0,
      route: { page: "calendar", tab: "base" },
    },
    {
      label: "Catálogo académico",
      detail: `${institution.areas.length} áreas · ${institution.subjects.length} materias`,
      done: institution.areas.length > 0 && institution.subjects.length > 0,
      route:
        institution.areas.length > 0
          ? { page: "academic", tab: "subjects" }
          : { page: "academic", tab: "areas" },
    },
    {
      label: "Demanda esperada",
      detail: `${institution.demands.length} demanda${institution.demands.length === 1 ? "" : "s"} por materia y turno`,
      done: institution.demands.length > 0,
      route: { page: "academic", tab: "demand" },
    },
    {
      label: "Oferta de grupos",
      detail: `${institution.groups.length} grupo${institution.groups.length === 1 ? "" : "s"} ofertado${institution.groups.length === 1 ? "" : "s"}`,
      done: institution.groups.length > 0,
      route: { page: "academic", tab: "offer" },
    },
    {
      label: "Recursos",
      detail: `${institution.spaces.length} espacios · ${teachersWithAreas}/${institution.teachers.length} docentes con áreas`,
      done:
        institution.spaces.length > 0 &&
        institution.teachers.length > 0 &&
        teachersWithAreas > 0,
      route:
        institution.spaces.length === 0
          ? { page: "spaces" }
          : { page: "resources", tab: "teachers" },
    },
    {
      label: "Plan semanal válido",
      detail:
        plan.assignments.length === 0
          ? "sin sesiones ubicadas"
          : validation.valid
            ? `${plan.assignments.length} asignaciones · sin incidencias`
            : `${plan.assignments.length} asignaciones · ${incidences} incidencia${incidences === 1 ? "" : "s"}`,
      done: plan.assignments.length > 0 && validation.valid,
      route: { page: "plan" },
    },
  ];

  const doneCount = steps.filter((step) => step.done).length;

  return (
    <div className="grid gap-4">
      {doneCount < steps.length ? (
        <section className="grid gap-3 rounded-2xl border border-line bg-surface p-5 shadow-card">
          <div className="flex flex-wrap items-start justify-between gap-2">
            <div className="grid gap-1">
              <h3 className="text-sm font-semibold tracking-tight text-ink">Guía de configuración</h3>
              <p className="text-xs leading-relaxed text-ink-muted">
                Seguí el orden sugerido para dejar la oferta lista. Hacé clic en un paso para ir
                directo.
              </p>
            </div>
            <span className="rounded-full border border-line bg-surface-soft px-2.5 py-0.5 text-[11px] font-semibold tabular-nums text-ink-muted">
              {doneCount}/{steps.length} completados
            </span>
          </div>
          <ol className="grid gap-1.5 md:grid-cols-2">
            {steps.map((step, index) => (
              <li key={step.label}>
                <button
                  type="button"
                  className={cx(
                    "flex w-full cursor-pointer items-start gap-2.5 rounded-xl border px-3 py-2 text-left transition-colors",
                    step.done
                      ? "border-line bg-surface-soft text-ink-muted hover:border-line-strong"
                      : "border-brand-200 bg-brand-50 text-ink hover:border-brand-600",
                  )}
                  onClick={() => onNavigate(step.route)}
                >
                  {step.done ? (
                    <CircleCheck className="mt-0.5 size-4 shrink-0 text-brand-600" aria-hidden="true" />
                  ) : (
                    <Circle className="mt-0.5 size-4 shrink-0 text-brand-600" aria-hidden="true" />
                  )}
                  <span className="grid min-w-0 gap-0.5">
                    <span className="text-[13px] font-semibold leading-tight">
                      {index + 1}. {step.label}
                    </span>
                    <span className="truncate text-xs text-ink-faint">{step.detail}</span>
                  </span>
                </button>
              </li>
            ))}
          </ol>
        </section>
      ) : null}

      <div className="grid gap-4 md:grid-cols-2 xl:grid-cols-6">
        <button
          type="button"
          className={cx(
            CARD,
            "md:col-span-2 xl:col-span-3",
            validation.valid
              ? "border-success-line bg-gradient-to-br from-surface to-brand-50"
              : "border-danger-line bg-gradient-to-br from-surface to-danger-bg",
          )}
          onClick={() => onNavigate({ page: "analysis", tab: "validation" })}
        >
          <span className="flex items-center justify-between gap-2">
            <span className="text-[11px] font-semibold uppercase tracking-[0.12em] text-ink-muted">
              Estado general
            </span>
            <span
              className={cx(
                "inline-flex items-center rounded-full border bg-surface px-2.5 py-0.5 text-[11px] font-semibold",
                validation.valid ? "border-success-line text-brand-800" : "border-danger-line text-danger",
              )}
            >
              {validation.valid ? "Válida" : "Con incidencias"}
            </span>
          </span>
          <strong className="text-xl font-semibold tracking-tight text-ink sm:text-2xl">
            {validation.valid ? "Oferta válida" : "Oferta con incidencias"}
          </strong>
          <span className="text-[13px] leading-relaxed text-ink-muted">
            {validation.violations.length} violaciones · {validation.modelErrors.length} errores de
            modelo · {validation.unplaced.length} sesiones sin ubicar
          </span>
          <span className="mt-1 text-[11px] text-ink-faint">
            Persistencia: {storageLabel(workspace.storage)} · {savedAtLabel(lastSavedAt)}
          </span>
        </button>

        <button
          type="button"
          className={cx(CARD, "border-line md:col-span-2 xl:col-span-3")}
          onClick={() => onNavigate({ page: "calendar", tab: "base" })}
        >
          <CardKicker>01 · Calendario</CardKicker>
          <strong className="text-lg font-semibold tracking-tight text-ink">
            Jornada base · {activeDays} día{activeDays === 1 ? "" : "s"} activo
            {activeDays === 1 ? "" : "s"}
          </strong>
          <span className="text-[13px] leading-relaxed text-ink-muted">
            {reservedCount} reserva{reservedCount === 1 ? "" : "s"} general
            {reservedCount === 1 ? "" : "es"}
          </span>
        </button>

        <button
          type="button"
          className={cx(CARD, "border-line xl:col-span-2")}
          onClick={() => onNavigate({ page: "academic", tab: "offer" })}
        >
          <CardKicker>02 · Oferta</CardKicker>
          <strong className="text-lg font-semibold tracking-tight text-ink">
            {institution.groups.length} grupos
          </strong>
          <span className="text-[13px] leading-relaxed text-ink-muted">
            {institution.subjects.length} materias · {institution.demands.length} demandas ·{" "}
            {institution.areas.length} áreas
          </span>
        </button>

        <button
          type="button"
          className={cx(CARD, "border-line xl:col-span-2")}
          onClick={() => onNavigate({ page: "spaces" })}
        >
          <CardKicker>03 · Espacios</CardKicker>
          <strong className="text-lg font-semibold tracking-tight text-ink">
            {institution.spaces.length} espacios
          </strong>
          <span className="text-[13px] leading-relaxed text-ink-muted">
            {placementsCount} ubicados en el plano
          </span>
        </button>

        <button
          type="button"
          className={cx(CARD, "border-line xl:col-span-2")}
          onClick={() => onNavigate({ page: "resources", tab: "teachers" })}
        >
          <CardKicker>04 · Recursos</CardKicker>
          <strong className="text-lg font-semibold tracking-tight text-ink">
            {institution.teachers.length} docentes
          </strong>
          <span className="text-[13px] leading-relaxed text-ink-muted">
            {teacherAlerts} alerta{teacherAlerts === 1 ? "" : "s"} de carga docente ·{" "}
            {teachersWithAreas} habilitados
          </span>
        </button>

        <button
          type="button"
          className={cx(CARD, "border-line md:col-span-2 xl:col-span-2")}
          onClick={() => onNavigate({ page: "plan" })}
        >
          <CardKicker>05 · Plan semanal</CardKicker>
          <strong className="text-lg font-semibold tracking-tight text-ink">
            {scheduledSessions}/{requiredSessions} sesiones ubicadas
          </strong>
          <span className="text-[13px] leading-relaxed text-ink-muted">
            {plan.assignments.length} asignaciones · {evaluation.demand.unplacedSessions} sin ubicar
          </span>
        </button>

        <button
          type="button"
          className={cx(CARD, "border-line md:col-span-2 xl:col-span-4")}
          onClick={() => onNavigate({ page: "analysis", tab: "overview" })}
        >
          <CardKicker>06 · Análisis</CardKicker>
          <span className="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1">
            <strong className="text-lg font-semibold tracking-tight text-ink">
              {percent(evaluation.demand.completionRatio)} de cobertura
            </strong>
            <span className="text-[13px] leading-relaxed text-ink-muted">
              {evaluation.demand.scheduledPeriods}/{evaluation.demand.requiredPeriods} períodos
            </span>
          </span>
        </button>
      </div>
    </div>
  );
}
