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
    <section className="page-section">
      <div className="page-heading">
        <div>
          <p className="eyebrow">05 · Evaluación</p>
          <h2>Análisis</h2>
          <p className="muted">Diagnóstico de cobertura, carga docente, uso y capacidad.</p>
        </div>
      </div>

      <Subnav items={TABS} active={tab} onChange={onTabChange} label="Reportes de análisis" />

      <section className="panel view-panel">
        {tab === "overview" ? (
          <div className="view-stack">
            <DemandCards demand={evaluation.demand} />
            <div className="report-columns">
              <div className="report-block">
                <h4>Capacidad orientativa</h4>
                <CapacityTable capacity={evaluation.capacity} />
              </div>
              <div className="report-block">
                <h4>Alertas blandas</h4>
                <p className="muted">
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
          <div className="view-stack">
            <section className="report-block">
              <h4>Capacidad orientativa</h4>
              <CapacityTable capacity={evaluation.capacity} />
            </section>
            <section className="report-block">
              <h4>Uso por franja ({evaluation.slotUsage.length})</h4>
              <SlotUsageTable slots={evaluation.slotUsage} />
            </section>
          </div>
        ) : null}
      </section>
    </section>
  );
}
