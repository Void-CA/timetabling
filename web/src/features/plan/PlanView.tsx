import { useEffect, useState } from "react";
import { assignSchedule, downloadOfferFile } from "../../workspace/api";
import { GenerationPreview, PreviewNotice } from "../../shared/GenerationPreview";
import { Badge } from "../../ui/Badge";
import { Button } from "../../ui/Button";
import { cx } from "../../ui/cx";
import { PageHeading } from "../../ui/PageHeading";
import { panelClass } from "../../ui/Panel";
import { PlanEditor } from "./components/PlanEditor";
import { ScheduleView } from "./components/ScheduleView";
import { ValidationPanel } from "../../shared/ValidationPanel";
import { WeeklyBoard } from "./components/WeeklyBoard";
import { Subnav } from "../../shared/Subnav";
import type { GenerationPreviewDto } from "../../workspace/types";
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
    replaceWorkspace,
    focusGroupId,
    focusGroup,
    clearFocusGroup,
  } = useWorkspace();
  const [tab, setTab] = useState<PlanTab>("editor");
  const [exporting, setExporting] = useState(false);
  const [exportNotice, setExportNotice] = useState<{
    tone: "danger" | "success" | "neutral";
    text: string;
  } | null>(null);
  const [assignBusy, setAssignBusy] = useState<"preview" | "apply" | null>(null);
  const [assignPreview, setAssignPreview] = useState<GenerationPreviewDto | null>(null);
  const [assignNotice, setAssignNotice] = useState<{
    tone: "danger" | "success" | "neutral";
    text: string;
  } | null>(null);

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
  const { schedule, validation, temporal, evaluation } = workspace.results;
  const focusLabel = focusGroupId
    ? institution.groups.find((group) => group.id === focusGroupId)?.id ?? null
    : null;

  const focusGroupInEditor = (groupId: string) => {
    focusGroup(groupId);
    setTab("editor");
  };

  const exportOffer = async () => {
    setExporting(true);
    setExportNotice(null);
    try {
      await downloadOfferFile();
      setExportNotice({ tone: "success", text: "Oferta exportada en XLSX." });
    } catch (cause) {
      setExportNotice({
        tone: "danger",
        text: cause instanceof Error ? cause.message : "No se pudo exportar la oferta.",
      });
    } finally {
      setExporting(false);
    }
  };

  const runAssign = async (dryRun: boolean) => {
    setAssignBusy(dryRun ? "preview" : "apply");
    setAssignNotice(null);
    try {
      const response = await assignSchedule({
        expectedRevision: workspace.revision,
        dryRun,
      });
      setAssignPreview(response.preview);
      if (dryRun) {
        setAssignNotice({
          tone: "neutral",
          text:
            response.preview.changes.length === 0
              ? "No hay sesiones pendientes para asignar."
              : `Previsualización: ${response.preview.changes.length} cambio(s); revisá y aplicá.`,
        });
      } else {
        replaceWorkspace(response.workspace);
        setAssignPreview(null);
        setAssignNotice({
          tone: "success",
          text:
            response.preview.changes.length === 0
              ? "Sin cambios: no había sesiones pendientes."
              : `Asignación aplicada: ${response.preview.changes.length} cambio(s).`,
        });
      }
    } catch (cause) {
      setAssignNotice({
        tone: "danger",
        text: cause instanceof Error ? cause.message : "No se pudieron asignar las sesiones.",
      });
    } finally {
      setAssignBusy(null);
    }
  };

  const incidenceCount =
    validation.modelErrors.length + validation.violations.length + validation.unplaced.length;

  return (
    <section className="grid gap-5">
      <PageHeading
        eyebrow="05 · Planificación"
        title="Plan semanal"
        description="Ubicá las sesiones y exportá la oferta cuando esté completa y válida."
      />

      <section
        className={cx(
          panelClass,
          "flex flex-wrap items-center justify-between gap-3 p-4",
        )}
      >
        <div className="flex flex-wrap items-center gap-2 text-xs text-ink-muted">
          <Badge tone={validation.valid ? "success" : "warning"}>
            {validation.valid ? "Oferta válida" : "Con incidencias"}
          </Badge>
          <span>
            {evaluation.demand.scheduledSessions}/{evaluation.demand.requiredSessions} sesiones
            ubicadas · {incidenceCount} incidencia{incidenceCount === 1 ? "" : "s"}
          </span>
        </div>
        <div className="flex flex-wrap gap-2">
          {!validation.valid ? (
            <Button variant="outline" size="sm" onClick={() => setTab("validation")}>
              Ver incidencias
            </Button>
          ) : null}
          {assignPreview && assignPreview.changes.length > 0 ? (
            <Button
              variant="primary"
              size="sm"
              disabled={assignBusy !== null}
              onClick={() => void runAssign(false)}
            >
              {assignBusy === "apply" ? "Aplicando…" : "Aplicar asignación"}
            </Button>
          ) : (
            <Button
              variant="soft"
              size="sm"
              disabled={assignBusy !== null}
              onClick={() => void runAssign(true)}
            >
              {assignBusy === "preview" ? "Asignando…" : "Asignar automáticamente"}
            </Button>
          )}
          <Button
            variant="primary"
            size="sm"
            disabled={!validation.valid || exporting}
            title={
              validation.valid
                ? "Descargar la oferta para inscripción"
                : "Resolvé las incidencias antes de exportar"
            }
            onClick={() => void exportOffer()}
          >
            {exporting ? "Exportando…" : "Exportar oferta XLSX"}
          </Button>
        </div>
      </section>

      {exportNotice ? (
        <PreviewNotice tone={exportNotice.tone}>{exportNotice.text}</PreviewNotice>
      ) : null}
      {assignNotice ? (
        <PreviewNotice tone={assignNotice.tone}>{assignNotice.text}</PreviewNotice>
      ) : null}
      {assignPreview ? <GenerationPreview preview={assignPreview} /> : null}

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
            onFocusGroup={focusGroupInEditor}
          />
        ) : null}
      </section>
    </section>
  );
}
