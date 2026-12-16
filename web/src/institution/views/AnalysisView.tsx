import { cx } from "../../ui/cx";
import { PageHeading } from "../../ui/PageHeading";
import { panelClass } from "../../ui/Panel";
import { CapacityTable } from "../components/evaluation/CapacityTable";
import { CoverageTable } from "../components/evaluation/CoverageTable";
import { DemandCards } from "../components/evaluation/DemandCards";
import { SlotUsageTable } from "../components/evaluation/SlotUsageTable";
import { TeacherLoadTables } from "../components/evaluation/TeacherLoadTables";
import { UtilizationTables } from "../components/evaluation/UtilizationTables";
import { ValidationPanel } from "../components/ValidationPanel";
import type { AnalysisTab } from "../routes";
import { Subnav } from "../shared/Subnav";
import { useWorkspace } from "../WorkspaceContext";

interface AnalysisViewProps {
  tab: AnalysisTab;
  onTabChange: (tab: AnalysisTab) => void;
}

const TABS: { id: AnalysisTab; label: string }[] = [
  { id: "overview", label: "Resumen" },
  { id: "validation", label: "Validación" },
  { id: "coverage", label: "Cobertura" },
  { id: "load", label: "Carga docente" },
  { id: "utilization", label: "Utilización" },
  { id: "capacity", label: "Capacidad" },
];

export function AnalysisView({ tab, onTabChange }: AnalysisViewProps) {
  const { workspace } = useWorkspace();
  if (!workspace) return null;

  const { institution } = workspace.parameters;
  const { validation, evaluation } = workspace.results;

  return (
    <section className="grid gap-5">
      <PageHeading
        eyebrow="05 · Evaluación"
        title="Análisis"
        description="Diagnóstico de cobertura, carga docente, uso y capacidad."
      />

      <Subnav items={TABS} active={tab} onChange={onTabChange} label="Reportes de análisis" />

      <section className={cx(panelClass, "min-w-0 p-5 sm:p-6")}>
        {tab === "overview" ? (
          <div className="grid gap-5">
            <DemandCards demand={evaluation.demand} />
            <div className="grid gap-5 lg:grid-cols-2">
              <div className="grid content-start gap-3">
                <h4 className="text-sm font-semibold text-ink">Capacidad orientativa</h4>
                <CapacityTable capacity={evaluation.capacity} />
              </div>
              <div className="grid content-start gap-3">
                <h4 className="text-sm font-semibold text-ink">Alertas blandas</h4>
                <p className="text-[13px] leading-relaxed text-ink-muted">
                  {evaluation.teacherLoads.filter((load) => load.status !== "withinRecommended").length}{" "}
                  docentes fuera de la carga recomendada ·{" "}
                  {evaluation.teacherGroupPreferences.length} preferencias docente-grupo.
                </p>
              </div>
            </div>
          </div>
        ) : null}

        {tab === "validation" ? (
          <ValidationPanel validation={validation} institution={institution} />
        ) : null}

        {tab === "coverage" ? (
          <CoverageTable institution={institution} evaluation={evaluation} />
        ) : null}

        {tab === "load" ? (
          <TeacherLoadTables institution={institution} evaluation={evaluation} />
        ) : null}

        {tab === "utilization" ? (
          <UtilizationTables institution={institution} evaluation={evaluation} />
        ) : null}

        {tab === "capacity" ? (
          <div className="grid gap-5">
            <section className="grid content-start gap-3">
              <h4 className="text-sm font-semibold text-ink">Capacidad orientativa</h4>
              <CapacityTable capacity={evaluation.capacity} />
            </section>
            <section className="grid content-start gap-3">
              <h4 className="text-sm font-semibold text-ink">
                Uso por franja ({evaluation.slotUsage.length})
              </h4>
              <SlotUsageTable slots={evaluation.slotUsage} />
            </section>
          </div>
        ) : null}
      </section>
    </section>
  );
}
