import type { Route } from "../routes";
import { percent, savedAtLabel, storageLabel } from "../lib";
import type { WorkspaceResponse } from "../types";

interface OverviewBentoProps {
  workspace: WorkspaceResponse;
  lastSavedAt: Date | null;
  onNavigate: (route: Route) => void;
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
    <div className="bento-grid">
      <button
        type="button"
        className={validation.valid ? "bento-card status-card success" : "bento-card status-card danger"}
        onClick={() => onNavigate({ page: "analysis", tab: "validation" })}
      >
        <span className="bento-kicker">Estado general</span>
        <strong className="bento-title">{validation.valid ? "Semana válida" : "Semana con incidencias"}</strong>
        <span className="bento-meta">
          {validation.violations.length} violaciones · {validation.modelErrors.length} errores de modelo ·{" "}
          {validation.unplaced.length} sesiones sin ubicar
        </span>
        <span className="bento-storage">
          Persistencia: {storageLabel(workspace.storage)} · {savedAtLabel(lastSavedAt)}
        </span>
      </button>

      <button
        type="button"
        className="bento-card"
        onClick={() => onNavigate({ page: "calendar" })}
      >
        <span className="bento-kicker">01 · Calendario</span>
        <strong className="bento-title">
          Jornada base · {activeDays} día{activeDays === 1 ? "" : "s"} activo
          {activeDays === 1 ? "" : "s"}
        </strong>
        <span className="bento-meta">
          {reservedCount} reserva{reservedCount === 1 ? "" : "s"} general
          {reservedCount === 1 ? "" : "es"}
        </span>
      </button>

      <button
        type="button"
        className="bento-card"
        onClick={() => onNavigate({ page: "academic", tab: "sections" })}
      >
        <span className="bento-kicker">02 · Académico</span>
        <strong className="bento-title">{institution.sections.length} secciones</strong>
        <span className="bento-meta">
          {institution.subjects.length} materias · {institution.studentGroups.length} grupos ·{" "}
          {institution.areas.length} áreas
        </span>
      </button>

      <button
        type="button"
        className="bento-card"
        onClick={() => onNavigate({ page: "resources", tab: "spaces" })}
      >
        <span className="bento-kicker">03 · Recursos</span>
        <strong className="bento-title">
          {institution.spaces.length} espacios · {institution.teachers.length} docentes
        </strong>
        <span className="bento-meta">
          {teacherAlerts} alerta{teacherAlerts === 1 ? "" : "s"} de carga docente
        </span>
      </button>

      <button
        type="button"
        className="bento-card"
        onClick={() => onNavigate({ page: "plan" })}
      >
        <span className="bento-kicker">04 · Plan semanal</span>
        <strong className="bento-title">
          {scheduledSessions}/{requiredSessions} sesiones ubicadas
        </strong>
        <span className="bento-meta">
          {plan.assignments.length} asignaciones · {evaluation.demand.unplacedSessions} sin ubicar
        </span>
      </button>

      <button
        type="button"
        className="bento-card"
        onClick={() => onNavigate({ page: "analysis", tab: "overview" })}
      >
        <span className="bento-kicker">05 · Análisis</span>
        <strong className="bento-title">{percent(evaluation.demand.completionRatio)} de cobertura</strong>
        <span className="bento-meta">
          {evaluation.demand.scheduledPeriods}/{evaluation.demand.requiredPeriods} períodos ·{" "}
          {evaluation.teacherGroupPreferences.length} preferencias blandas
        </span>
      </button>
    </div>
  );
}
