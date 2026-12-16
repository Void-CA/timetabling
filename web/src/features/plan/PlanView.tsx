import { useState } from "react";
import { cx } from "../../ui/cx";
import { PageHeading } from "../../ui/PageHeading";
import { panelClass } from "../../ui/Panel";
import { PlanEditor } from "./components/PlanEditor";
import { ScheduleView } from "./components/ScheduleView";
import { ValidationPanel } from "../../shared/ValidationPanel";
import { WeeklyBoard } from "./components/WeeklyBoard";
import { Subnav } from "../../shared/Subnav";
import { useWorkspace } from "../../workspace/WorkspaceContext";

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
    <section className="grid gap-5">
      <PageHeading
        eyebrow="04 · Planificación"
        title="Plan semanal"
        description="Ubicá las sesiones requeridas y revisá la asignación resultante."
      />

      <Subnav items={TABS} active={tab} onChange={setTab} label="Plan semanal" />

      <section className={cx(panelClass, "min-w-0 p-5 sm:p-6")}>
        {tab === "editor" ? (
          <div className="grid gap-4">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <h3 className="text-base font-semibold tracking-tight text-ink">
                Sesiones requeridas
              </h3>
              <span className="text-xs text-ink-faint">{plan.assignments.length} asignadas</span>
            </div>
            <PlanEditor institution={institution} plan={plan} onChange={updatePlan} />
          </div>
        ) : null}

        {tab === "assignment" ? (
          <div className="grid gap-4">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <h3 className="text-base font-semibold tracking-tight text-ink">Semana asignada</h3>
              <span className="text-xs text-ink-faint">{schedule.length} sesiones</span>
            </div>
            <WeeklyBoard
              institution={institution}
              calendar={institution.calendar}
              schedule={schedule}
            />
            <details className="rounded-xl border border-line bg-surface-soft px-4 py-3">
              <summary className="cursor-pointer text-[13px] font-medium text-ink-muted hover:text-brand-800">
                Ver asignación como tabla
              </summary>
              <div className="mt-3">
                <ScheduleView institution={institution} schedule={schedule} />
              </div>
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
