import { cx } from "../../ui/cx";
import { PageHeading } from "../../ui/PageHeading";
import { panelClass } from "../../ui/Panel";
import { AvailabilityBoundsTable } from "./components/AvailabilityBoundsTable";
import { CoverageTable } from "./components/CoverageTable";
import { DemandCards } from "./components/DemandCards";
import { SlotUsageTable } from "./components/SlotUsageTable";
import { TeacherLoadTables } from "./components/TeacherLoadTables";
import { UtilizationTables } from "./components/UtilizationTables";
import { ValidationPanel } from "../../shared/ValidationPanel";
import { ANALYSIS_TABS, type AnalysisTab } from "./tabs";
import { Subnav } from "../../shared/Subnav";
import { useWorkspace } from "../../workspace/WorkspaceContext";
import { navigate } from "../../app/routes";
import { groupLabel } from "../../workspace/format";

interface AnalysisViewProps {
  tab: AnalysisTab;
  onTabChange: (tab: AnalysisTab) => void;
}

export function AnalysisView({ tab, onTabChange }: AnalysisViewProps) {
  const { workspace, focusGroup } = useWorkspace();
  if (!workspace) return null;

  const { institution } = workspace.parameters;
  const { validation, evaluation } = workspace.results;
  const occupancy = evaluation.occupancy ?? [];

  return (
    <section className="grid gap-5">
      <PageHeading
        eyebrow="06 · Diagnóstico"
        title="Análisis"
        description="Diagnóstico de la oferta: validación, cobertura, carga docente y uso de recursos."
      />

      <Subnav items={ANALYSIS_TABS} active={tab} onChange={onTabChange} label="Reportes de análisis" />

      <section className={cx(panelClass, "min-w-0 p-5 sm:p-6")}>
        {tab === "overview" ? (
          <div className="grid gap-5">
            <DemandCards demand={evaluation.demand} />
            <div className="grid gap-5 lg:grid-cols-2">
              <div className="grid content-start gap-3">
                <h4 className="text-sm font-semibold text-ink">Cota de disponibilidad</h4>
                <AvailabilityBoundsTable bounds={evaluation.availabilityBounds} />
                <p className="text-xs leading-relaxed text-ink-faint">
                  Cota superior basada solo en disponibilidad de recursos. No considera
                  compatibilidad, demanda ni capacidad institucional.
                </p>
              </div>
              <div className="grid content-start gap-3">
                <h4 className="text-sm font-semibold text-ink">Alertas de carga</h4>
                <p className="text-[13px] leading-relaxed text-ink-muted">
                  {evaluation.teacherLoads.filter((load) => load.status !== "withinRecommended").length}{" "}
                  docentes fuera de la carga recomendada.
                </p>
              </div>
            </div>
            {occupancy.some(
              (item) => item.status === "overCapacity" || item.status === "underCapacity",
            ) ? (
              <section className="grid gap-2">
                <h4 className="text-sm font-semibold text-ink">Ajustes por inscripción real</h4>
                <ul className="m-0 grid list-disc gap-1.5 pl-5 text-[13px] text-ink-muted marker:text-ink-faint">
                  {occupancy
                    .filter(
                      (item) =>
                        item.status === "overCapacity" || item.status === "underCapacity",
                    )
                    .map((item) => (
                      <li key={item.groupId}>
                        {groupLabel(institution, item.groupId)}:{" "}
                        {item.status === "overCapacity" ? "sobrecupo" : "subocupado"} —{" "}
                        {item.enrolledStudents} inscriptos para un cupo de {item.plannedStudents}
                      </li>
                    ))}
                </ul>
              </section>
            ) : null}
          </div>
        ) : null}

        {tab === "validation" ? (
          <ValidationPanel
            validation={validation}
            institution={institution}
            onFocusGroup={(groupId) => {
              focusGroup(groupId);
              navigate({ page: "offer", step: "schedule" });
            }}
          />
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

        {tab === "availability" ? (
          <div className="grid gap-5">
            <section className="grid content-start gap-3">
              <h4 className="text-sm font-semibold text-ink">Cota de disponibilidad</h4>
              <AvailabilityBoundsTable bounds={evaluation.availabilityBounds} />
              <p className="text-xs leading-relaxed text-ink-faint">
                Cota superior basada solo en disponibilidad de recursos. No considera
                compatibilidad, demanda ni capacidad institucional.
              </p>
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
