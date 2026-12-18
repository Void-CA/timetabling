import { ArrowUpRight } from "lucide-react";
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

  return (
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
              validation.valid
                ? "border-success-line text-brand-800"
                : "border-danger-line text-danger",
            )}
          >
            {validation.valid ? "Válida" : "Con incidencias"}
          </span>
        </span>
        <strong className="text-xl font-semibold tracking-tight text-ink sm:text-2xl">
          {validation.valid ? "Semana válida" : "Semana con incidencias"}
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
        onClick={() => onNavigate({ page: "calendar" })}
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
        onClick={() => onNavigate({ page: "academic", tab: "sections" })}
      >
        <CardKicker>02 · Académico</CardKicker>
        <strong className="text-lg font-semibold tracking-tight text-ink">
          {institution.sections.length} secciones
        </strong>
        <span className="text-[13px] leading-relaxed text-ink-muted">
          {institution.subjects.length} materias · {institution.studyPlans.length} planes ·{" "}
          {institution.studentGroups.length} grupos · {institution.areas.length} áreas
        </span>
      </button>

      <button
        type="button"
        className={cx(CARD, "border-line xl:col-span-2")}
        onClick={() => onNavigate({ page: "resources", tab: "spaces" })}
      >
        <CardKicker>03 · Recursos</CardKicker>
        <strong className="text-lg font-semibold tracking-tight text-ink">
          {institution.spaces.length} espacios · {institution.teachers.length} docentes
        </strong>
        <span className="text-[13px] leading-relaxed text-ink-muted">
          {teacherAlerts} alerta{teacherAlerts === 1 ? "" : "s"} de carga docente
        </span>
      </button>

      <button
        type="button"
        className={cx(CARD, "border-line md:col-span-2 xl:col-span-2")}
        onClick={() => onNavigate({ page: "plan" })}
      >
        <CardKicker>04 · Plan semanal</CardKicker>
        <strong className="text-lg font-semibold tracking-tight text-ink">
          {scheduledSessions}/{requiredSessions} sesiones ubicadas
        </strong>
        <span className="text-[13px] leading-relaxed text-ink-muted">
          {plan.assignments.length} asignaciones · {evaluation.demand.unplacedSessions} sin ubicar
        </span>
      </button>

      <button
        type="button"
        className={cx(CARD, "border-line md:col-span-2 xl:col-span-6")}
        onClick={() => onNavigate({ page: "analysis", tab: "overview" })}
      >
        <CardKicker>05 · Análisis</CardKicker>
        <span className="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1">
          <strong className="text-lg font-semibold tracking-tight text-ink">
            {percent(evaluation.demand.completionRatio)} de cobertura
          </strong>
          <span className="text-[13px] leading-relaxed text-ink-muted">
            {evaluation.demand.scheduledPeriods}/{evaluation.demand.requiredPeriods} períodos ·{" "}
            {evaluation.teacherGroupPreferences.length} preferencias blandas
          </span>
        </span>
      </button>
    </div>
  );
}
