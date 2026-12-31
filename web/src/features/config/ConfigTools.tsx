import { useState } from "react";
import { Loader2, RotateCcw } from "lucide-react";
import { PreviewNotice } from "../../shared/GenerationPreview";
import { ConfirmButton } from "../../ui/ConfirmButton";
import { blankWorkspace } from "../../workspace/api";
import { useWorkspace } from "../../workspace/WorkspaceContext";
import { ImportPage } from "../academic/pages/ImportPage";

export function ConfigTools() {
  const { workspace, replaceWorkspace } = useWorkspace();
  const [busy, setBusy] = useState(false);
  const [notice, setNotice] = useState<{
    tone: "neutral" | "danger" | "success";
    text: string;
  } | null>(null);

  if (!workspace) return null;

  const startBlank = async () => {
    setBusy(true);
    setNotice(null);
    try {
      const response = await blankWorkspace();
      replaceWorkspace(response);
      setNotice({
        tone: "neutral",
        text: "Se creó un catálogo vacío con el calendario predeterminado. Podés empezar cargando carreras, docentes, espacios y materias.",
      });
    } catch (cause) {
      setNotice({
        tone: "danger",
        text: cause instanceof Error ? cause.message : "No se pudo crear el catálogo vacío.",
      });
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="grid gap-3">
      <details className="rounded-xl border border-line bg-surface p-4">
        <summary className="cursor-pointer text-sm font-semibold text-ink">
          Importación avanzada (CSV / TSV)
        </summary>
        <p className="mb-3 mt-1 text-xs leading-relaxed text-ink-muted">
          Vía alternativa por tabla para carreras, malla curricular, materias, docentes, espacios,
          demanda, disponibilidad e inscripción real. Para el uso habitual, cada sección tiene su
          plantilla XLSX.
        </p>
        <ImportPage />
      </details>

      <section className="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-line bg-surface-soft px-4 py-3">
        <div className="grid gap-0.5">
          <span className="text-xs font-semibold text-ink">¿Empezar desde cero?</span>
          <span className="max-w-3xl text-xs leading-relaxed text-ink-muted">
            Vacía carreras, malla curricular, catálogo de materias y áreas, demanda, grupos,
            docentes, espacios y plan semanal. Se conserva el calendario predeterminado.
          </span>
        </div>
        <ConfirmButton
          variant="danger"
          size="sm"
          disabled={busy}
          onConfirm={() => void startBlank()}
          confirmTitle="Empezar desde cero"
          confirmMessage="Se eliminarán las carreras, la malla curricular, las áreas, materias, demanda, grupos, docentes, espacios y el plan semanal actuales. No se puede deshacer."
          confirmLabel="Empezar de cero"
        >
          {busy ? (
            <Loader2 className="size-3.5 animate-spin" aria-hidden="true" />
          ) : (
            <RotateCcw className="size-3.5" aria-hidden="true" />
          )}
          Empezar de cero
        </ConfirmButton>
      </section>

      {notice ? <PreviewNotice tone={notice.tone}>{notice.text}</PreviewNotice> : null}
    </div>
  );
}
