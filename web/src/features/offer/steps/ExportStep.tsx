import { useState } from "react";
import { AlertTriangle, CheckCircle2, Download } from "lucide-react";
import { navigate } from "../../../app/routes";
import { downloadOfferFile } from "../../../workspace/api";
import { groupLabel } from "../../../workspace/format";
import { PreviewNotice } from "../../../shared/GenerationPreview";
import { useWorkspace } from "../../../workspace/WorkspaceContext";
import { Badge } from "../../../ui/Badge";
import { Button } from "../../../ui/Button";
import { panelClass } from "../../../ui/Panel";
import { cx } from "../../../ui/cx";

interface ExportStepProps {
  onBack: () => void;
}

export function ExportStep({ onBack }: ExportStepProps) {
  const { workspace } = useWorkspace();
  const [busy, setBusy] = useState(false);
  const [notice, setNotice] = useState<{
    tone: "danger" | "success";
    text: string;
  } | null>(null);

  if (!workspace) return null;
  const { institution } = workspace.parameters;
  const { validation, evaluation } = workspace.results;
  const occupancy = evaluation.occupancy ?? [];
  const alerts = occupancy.filter(
    (item) => item.status === "overCapacity" || item.status === "underCapacity",
  );
  const incidences =
    validation.modelErrors.length + validation.violations.length + validation.unplaced.length;

  const download = async () => {
    setBusy(true);
    setNotice(null);
    try {
      await downloadOfferFile();
      setNotice({ tone: "success", text: "Oferta exportada como oferta-ulsa.xlsx." });
    } catch (cause) {
      setNotice({
        tone: "danger",
        text: cause instanceof Error ? cause.message : "No se pudo exportar la oferta.",
      });
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="grid gap-5">
      <section className={cx(panelClass, "grid min-w-0 gap-5 p-5 sm:p-6")}>
        <div className="grid gap-1">
          <h3 className="text-base font-semibold tracking-tight text-ink">Exportar oferta</h3>
          <p className="text-xs leading-relaxed text-ink-muted">
            La planilla contiene una fila por sesión con materia, carrera(s), año, cuatrimestre,
            grupo, turno, docente, día, horario, aula y cupo.
          </p>
        </div>

        {validation.valid ? (
          <>
            <div className="grid gap-3 rounded-xl border border-success-line bg-success-bg p-4 sm:grid-cols-3">
              <div className="grid gap-0.5">
                <span className="text-[11px] uppercase tracking-wide text-brand-700">Grupos</span>
                <strong className="text-xl font-semibold text-ink">
                  {institution.groups.length}
                </strong>
              </div>
              <div className="grid gap-0.5">
                <span className="text-[11px] uppercase tracking-wide text-brand-700">Sesiones</span>
                <strong className="text-xl font-semibold text-ink">
                  {evaluation.demand.scheduledSessions}/{evaluation.demand.requiredSessions}
                </strong>
              </div>
              <div className="grid gap-0.5">
                <span className="text-[11px] uppercase tracking-wide text-brand-700">Estado</span>
                <span className="inline-flex items-center gap-1.5 text-sm font-semibold text-brand-800">
                  <CheckCircle2 className="size-4" aria-hidden="true" />
                  Lista para inscribir
                </span>
              </div>
            </div>

            <div className="flex flex-wrap items-center gap-3">
              <Button
                variant="primary"
                size="md"
                disabled={busy}
                onClick={() => void download()}
              >
                <Download className="size-4" aria-hidden="true" />
                {busy ? "Generando archivo…" : "Descargar oferta XLSX"}
              </Button>
              <span className="text-xs text-ink-faint">Archivo: oferta-ulsa.xlsx</span>
            </div>
          </>
        ) : (
          <div className="grid gap-3 rounded-xl border border-danger-line bg-danger-bg p-4">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <span className="inline-flex items-center gap-2 text-sm font-semibold text-danger">
                <AlertTriangle className="size-4" aria-hidden="true" />
                La oferta todavía tiene {incidences} incidencia{incidences === 1 ? "" : "s"}.
              </span>
              <Badge tone="danger">No se puede exportar</Badge>
            </div>
            <p className="text-xs leading-relaxed text-ink-muted">
              Volvé al paso de horario para resolver las incidencias antes de descargar.
            </p>
            <div>
              <Button variant="outline" size="sm" onClick={onBack}>
                Volver al horario
              </Button>
            </div>
          </div>
        )}

        {notice ? <PreviewNotice tone={notice.tone}>{notice.text}</PreviewNotice> : null}

        {alerts.length > 0 ? (
          <section className="grid gap-2 rounded-xl border border-line bg-surface-soft p-4">
            <h4 className="text-sm font-semibold text-ink">Inscripción real</h4>
            <ul className="m-0 grid gap-1.5 pl-5 text-[13px] text-ink-muted">
              {alerts.map((item) => (
                <li key={item.groupId}>
                  {groupLabel(institution, item.groupId)}:{" "}
                  {item.status === "overCapacity" ? "sobrecupo" : "subocupado"} —{" "}
                  {item.enrolledStudents} inscriptos para un cupo de {item.plannedStudents}
                </li>
              ))}
            </ul>
            <p className="text-[11px] leading-relaxed text-ink-faint">
              Los ajustes de inscripción real son informativos; podés revisarlos desde Grupos o
              Análisis.
            </p>
          </section>
        ) : null}

        <div className="flex flex-wrap items-center justify-between gap-3 border-t border-line pt-4">
          <Button variant="outline" size="md" onClick={onBack}>
            Anterior
          </Button>
          <div className="flex flex-wrap gap-2">
            <Button
              variant="ghost"
              size="sm"
              onClick={() => navigate({ page: "analysis", tab: "overview" })}
            >
              Ver diagnóstico completo
            </Button>
            <Button
              variant="ghost"
              size="sm"
              onClick={() => navigate({ page: "offer", step: "demand" })}
            >
              Revisar demanda
            </Button>
          </div>
        </div>
      </section>
    </div>
  );
}
