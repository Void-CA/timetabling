import { useState } from "react";
import { ArrowRight, WandSparkles } from "lucide-react";
import { navigate } from "../../../app/routes";
import { assignSchedule } from "../../../workspace/api";
import { GenerationPreview, PreviewNotice } from "../../../shared/GenerationPreview";
import { ValidationPanel } from "../../../shared/ValidationPanel";
import { PlanEditor } from "../../plan/components/PlanEditor";
import { ScheduleView } from "../../plan/components/ScheduleView";
import { WeeklyBoard } from "../../plan/components/WeeklyBoard";
import type { GenerationPreviewDto } from "../../../workspace/types";
import { useWorkspace } from "../../../workspace/WorkspaceContext";
import { Badge } from "../../../ui/Badge";
import { Button } from "../../../ui/Button";
import { panelClass } from "../../../ui/Panel";
import { cx } from "../../../ui/cx";

interface ScheduleStepProps {
  onNext: () => void;
  onBack: () => void;
}

type Notice = { tone: "neutral" | "danger" | "success"; text: string };

export function ScheduleStep({ onNext, onBack }: ScheduleStepProps) {
  const {
    workspace,
    updatePlan,
    replaceWorkspace,
    focusGroupId,
    focusGroup,
    clearFocusGroup,
  } = useWorkspace();
  const [busy, setBusy] = useState<"preview" | "apply" | null>(null);
  const [preview, setPreview] = useState<GenerationPreviewDto | null>(null);
  const [notice, setNotice] = useState<Notice | null>(null);
  const [manualOpen, setManualOpen] = useState(false);
  const [manualTab, setManualTab] = useState<"editor" | "board">("editor");

  if (!workspace) return null;
  const { institution, plan } = workspace.parameters;
  const { validation, evaluation, temporal, schedule } = workspace.results;

  const incidenceCount =
    validation.modelErrors.length + validation.violations.length + validation.unplaced.length;

  const runAssign = async (dryRun: boolean) => {
    setBusy(dryRun ? "preview" : "apply");
    setNotice(null);
    try {
      const response = await assignSchedule({
        expectedRevision: workspace.revision,
        dryRun,
      });
      setPreview(response.preview);
      if (dryRun) {
        setNotice({
          tone: "neutral",
          text:
            response.preview.changes.length === 0
              ? "No hay sesiones pendientes para asignar."
              : `Previsualización: ${response.preview.changes.length} cambio(s) propuesto(s).`,
        });
      } else {
        replaceWorkspace(response.workspace);
        setPreview(null);
        setNotice({
          tone: "success",
          text:
            response.preview.changes.length === 0
              ? "Sin cambios: no había sesiones pendientes."
              : `Asignación aplicada: ${response.preview.changes.length} cambio(s).`,
        });
      }
    } catch (cause) {
      setNotice({
        tone: "danger",
        text: cause instanceof Error ? cause.message : "No se pudieron asignar las sesiones.",
      });
    } finally {
      setBusy(null);
    }
  };

  const focusGroupInManual = (groupId: string) => {
    focusGroup(groupId);
    setManualOpen(true);
    setManualTab("editor");
  };

  return (
    <div className="grid gap-5">
      <section className={cx(panelClass, "grid min-w-0 gap-5 p-5 sm:p-6")}>
        <div className="flex flex-wrap items-start justify-between gap-3">
          <div className="grid gap-1">
            <h3 className="text-base font-semibold tracking-tight text-ink">Horario</h3>
            <p className="text-xs leading-relaxed text-ink-muted">
              Dejá que la app ubique las sesiones pendientes y revisá el resultado. Si hace falta,
              podés ajustar a mano.
            </p>
          </div>
          <Badge tone={validation.valid ? "success" : "warning"}>
            {validation.valid ? "Oferta válida" : `${incidenceCount} incidencia${incidenceCount === 1 ? "" : "s"}`}
          </Badge>
        </div>

        <div className="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-line bg-surface-soft p-3">
          <div className="flex flex-wrap items-center gap-2 text-xs text-ink-muted">
            <span>
              <strong className="text-ink">
                {evaluation.demand.scheduledSessions}/{evaluation.demand.requiredSessions}
              </strong>{" "}
              sesiones ubicadas
            </span>
            <span>·</span>
            <span>
              {evaluation.demand.scheduledPeriods}/{evaluation.demand.requiredPeriods} períodos
            </span>
          </div>
          <div className="flex flex-wrap gap-2">
            <Button
              variant="outline"
              size="sm"
              onClick={() => navigate({ page: "analysis", tab: "overview" })}
            >
              Diagnóstico
            </Button>
            {preview && preview.changes.length > 0 ? (
              <Button
                variant="primary"
                size="sm"
                disabled={busy !== null}
                onClick={() => void runAssign(false)}
              >
                {busy === "apply" ? "Aplicando…" : "Aplicar asignación"}
              </Button>
            ) : (
              <Button
                variant="primary"
                size="sm"
                disabled={busy !== null}
                onClick={() => void runAssign(true)}
              >
                <WandSparkles className="size-3.5" aria-hidden="true" />
                {busy === "preview" ? "Asignando…" : "Asignar automáticamente"}
              </Button>
            )}
          </div>
        </div>

        {notice ? <PreviewNotice tone={notice.tone}>{notice.text}</PreviewNotice> : null}
        {preview ? <GenerationPreview preview={preview} /> : null}

        {!validation.valid ? (
          <div className="grid gap-3">
            <ValidationPanel
              validation={validation}
              institution={institution}
              onFocusGroup={focusGroupInManual}
            />
          </div>
        ) : (
          <p className="rounded-xl border border-success-line bg-success-bg px-3 py-2 text-xs text-brand-800">
            Todas las sesiones están ubicadas y sin conflictos. Podés continuar a la exportación.
          </p>
        )}

        <section className="grid gap-3 rounded-xl border border-line bg-surface-soft p-4">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div className="grid gap-0.5">
              <h4 className="text-sm font-semibold text-ink">Ajuste manual</h4>
              <p className="text-xs text-ink-faint">
                Solo si querés mover una sesión, cambiar docente o aula.
              </p>
            </div>
            <Button
              variant="outline"
              size="sm"
              onClick={() => setManualOpen((value) => !value)}
            >
              {manualOpen ? "Ocultar ajuste manual" : "Abrir ajuste manual"}
            </Button>
          </div>

          {manualOpen ? (
            <div className="grid gap-4">
              <div className="flex flex-wrap gap-2">
                <Button
                  variant={manualTab === "editor" ? "primary" : "soft"}
                  size="sm"
                  onClick={() => setManualTab("editor")}
                >
                  Sesiones
                </Button>
                <Button
                  variant={manualTab === "board" ? "primary" : "soft"}
                  size="sm"
                  onClick={() => setManualTab("board")}
                >
                  Semana
                </Button>
              </div>

              {manualTab === "editor" ? (
                <PlanEditor
                  institution={institution}
                  plan={plan}
                  onChange={updatePlan}
                  focusGroupId={focusGroupId}
                  onClearFocus={clearFocusGroup}
                />
              ) : (
                <div className="grid gap-4">
                  <WeeklyBoard
                    institution={institution}
                    calendar={institution.calendar}
                    plan={plan}
                    blocks={temporal.blocks}
                    onChange={updatePlan}
                  />
                  <details className="rounded-xl border border-line bg-surface p-3">
                    <summary className="cursor-pointer text-xs font-medium text-ink-muted">
                      Ver como tabla
                    </summary>
                    <div className="mt-3">
                      <ScheduleView institution={institution} schedule={schedule} />
                    </div>
                  </details>
                </div>
              )}
            </div>
          ) : null}
        </section>

        <div className="flex flex-wrap items-center justify-between gap-3 border-t border-line pt-4">
          <Button variant="outline" size="md" onClick={onBack}>
            Anterior
          </Button>
          <div className="flex flex-wrap items-center gap-3">
            {!validation.valid ? (
              <span className="text-xs text-ink-faint">
                Resolvé las incidencias para continuar.
              </span>
            ) : null}
            <Button variant="primary" size="md" disabled={!validation.valid} onClick={onNext}>
              Continuar a exportar
              <ArrowRight className="size-4" aria-hidden="true" />
            </Button>
          </div>
        </div>
      </section>
    </div>
  );
}
