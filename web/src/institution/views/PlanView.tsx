import { useState } from "react";
import { PlanEditor } from "../components/PlanEditor";
import { ScheduleView } from "../components/ScheduleView";
import { ValidationPanel } from "../components/ValidationPanel";
import { WeeklyBoard } from "../components/WeeklyBoard";
import { Subnav } from "../shared/Subnav";
import { useWorkspace } from "../WorkspaceContext";

type PlanTab = "editor" | "assignment" | "validation";

const TABS: { id: PlanTab; label: string }[] = [
  { id: "editor", label: "Editor de sesiones" },
  { id: "assignment", label: "Asignación semanal" },
  { id: "validation", label: "Incidencias" },
];

export function PlanView() {
  const { workspace, updatePlan } = useWorkspace();
  const [tab, setTab] = useState<PlanTab>("editor");
  if (!workspace) return null;

  const { institution, plan } = workspace.parameters;
  const { schedule, validation } = workspace.results;

  return (
    <section className="page-section">
      <div className="page-heading">
        <div>
          <p className="eyebrow">04 · Planificación</p>
          <h2>Plan semanal</h2>
          <p className="muted">Ubicá las sesiones requeridas y revisá la asignación resultante.</p>
        </div>
      </div>

      <Subnav items={TABS} active={tab} onChange={setTab} label="Plan semanal" />

      <section className="panel view-panel">
        {tab === "editor" ? (
          <div className="view-stack">
            <div className="panel-heading">
              <h3>Sesiones requeridas</h3>
              <span className="muted">{plan.assignments.length} asignadas</span>
            </div>
            <PlanEditor institution={institution} plan={plan} onChange={updatePlan} />
          </div>
        ) : null}

        {tab === "assignment" ? (
          <div className="view-stack">
            <div className="panel-heading">
              <h3>Semana asignada</h3>
              <span className="muted">{schedule.length} sesiones</span>
            </div>
            <WeeklyBoard
              institution={institution}
              calendar={institution.calendar}
              schedule={schedule}
            />
            <details className="report-details">
              <summary>Ver asignación como tabla</summary>
              <ScheduleView institution={institution} schedule={schedule} />
            </details>
          </div>
        ) : null}

        {tab === "validation" ? (
          <ValidationPanel validation={validation} institution={institution} />
        ) : null}
      </section>
    </section>
  );
}
