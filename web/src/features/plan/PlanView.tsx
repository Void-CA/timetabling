import { useEffect, useState } from "react";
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
  const {
    workspace,
    updatePlan,
    focusGroupId,
    focusGroup,
    clearFocusGroup,
  } = useWorkspace();
  const [tab, setTab] = useState<PlanTab>("editor");

  useEffect(() => {
    if (focusGroupId) setTab("editor");
  }, [focusGroupId]);

  useEffect(
    () => () => {
      clearFocusGroup();
    },
    [clearFocusGroup],
  );

  if (!workspace) return null;

  const { institution, plan } = workspace.parameters;
  const { schedule, validation, temporal } = workspace.results;
  const focusLabel = focusGroupId
    ? institution.groups.find((group) => group.id === focusGroupId)?.id ?? null
    : null;

  const focusGroupInEditor = (groupId: string) => {
    focusGroup(groupId);
    setTab("editor");
  };

  return (
    <section className="grid gap-5">
      <PageHeading
        eyebrow="05 · Planificación"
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
              <span className="text-xs text-ink-faint">
                {plan.assignments.length} asignadas{focusLabel ? " · filtro por grupo activo" : ""}
              </span>
            </div>
            <PlanEditor
              institution={institution}
              plan={plan}
              onChange={updatePlan}
              focusGroupId={focusGroupId}
              onClearFocus={clearFocusGroup}
            />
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
              plan={plan}
              blocks={temporal.blocks}
              onChange={updatePlan}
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
          <ValidationPanel
            validation={validation}
            institution={institution}
            onFocusSection={focusGroupInEditor}
          />
        ) : null}
      </section>
    </section>
  );
}
