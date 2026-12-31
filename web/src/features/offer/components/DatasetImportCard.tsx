import { useEffect, useRef, useState, type ChangeEvent } from "react";
import { Download, FileUp, Loader2 } from "lucide-react";
import { ChangeList, PreviewNotice } from "../../../shared/GenerationPreview";
import { Button } from "../../../ui/Button";
import { Field, inputClass } from "../../../ui/Field";
import { fetchDatasets, importDataset } from "../../../workspace/api";
import type { DatasetImportResponse, DatasetSchemaDto } from "../../../workspace/types";
import { useWorkspace } from "../../../workspace/WorkspaceContext";

interface DatasetImportCardProps {
  datasetId: string;
  className?: string;
}

export function DatasetImportCard({ datasetId, className }: DatasetImportCardProps) {
  const { workspace, replaceWorkspace } = useWorkspace();
  const [schema, setSchema] = useState<DatasetSchemaDto | null>(null);
  const [loadError, setLoadError] = useState<string | null>(null);
  const [file, setFile] = useState<File | null>(null);
  const [sourceReference, setSourceReference] = useState("");
  const [result, setResult] = useState<DatasetImportResponse | null>(null);
  const [busy, setBusy] = useState<"preview" | "apply" | null>(null);
  const [notice, setNotice] = useState<{
    tone: "neutral" | "danger" | "success";
    text: string;
  } | null>(null);
  const fileInputRef = useRef<HTMLInputElement | null>(null);

  useEffect(() => {
    const controller = new AbortController();
    fetchDatasets(controller.signal)
      .then((catalog) => {
        setSchema(catalog.datasets.find((item) => item.id === datasetId) ?? null);
        setLoadError(null);
      })
      .catch((cause: unknown) => {
        if (!controller.signal.aborted) {
          setLoadError(
            cause instanceof Error ? cause.message : "No se pudo cargar la plantilla",
          );
        }
      });
    return () => controller.abort();
  }, [datasetId]);

  if (!workspace) return null;

  const resetResult = () => {
    setResult(null);
    setNotice(null);
  };

  const onFile = (event: ChangeEvent<HTMLInputElement>) => {
    setFile(event.target.files?.[0] ?? null);
    resetResult();
  };

  const run = async (dryRun: boolean) => {
    if (!file) return;
    setBusy(dryRun ? "preview" : "apply");
    setNotice(null);
    try {
      const response = await importDataset({
        datasetId,
        file,
        expectedRevision: workspace.revision,
        dryRun,
        sourceReference: sourceReference.trim() || null,
      });
      setResult(response);
      if (!dryRun) {
        if (response.applied) {
          replaceWorkspace(response.workspace);
          setFile(null);
          if (fileInputRef.current) fileInputRef.current.value = "";
          setNotice({
            tone: "success",
            text: `Importación aplicada: ${response.changes.length} cambio${
              response.changes.length === 1 ? "" : "s"
            }.`,
          });
        } else {
          setNotice({
            tone: "danger",
            text:
              response.errors.length > 0
                ? "La importación no se aplicó porque el archivo tiene errores."
                : "No hay cambios para aplicar.",
          });
        }
      }
    } catch (cause) {
      setNotice({
        tone: "danger",
        text: cause instanceof Error ? cause.message : "No se pudo importar el archivo.",
      });
    } finally {
      setBusy(null);
    }
  };

  const canApply =
    result !== null &&
    result.errors.length === 0 &&
    result.changes.length > 0 &&
    !result.applied;

  return (
    <section className={`grid gap-3 rounded-xl border border-line bg-surface-soft p-4 ${className ?? ""}`}>
      {loadError ? (
        <p className="text-xs text-danger">{loadError}</p>
      ) : !schema ? (
        <p className="text-xs text-ink-faint">Cargando plantilla…</p>
      ) : (
        <>
          <div className="flex flex-wrap items-start justify-between gap-2">
            <div className="grid gap-0.5">
              <h4 className="text-sm font-semibold text-ink">{schema.title}</h4>
              <p className="text-xs leading-relaxed text-ink-muted">{schema.description}</p>
            </div>
            <a
              href={`/api/v1/import/datasets/${schema.id}/template`}
              className="inline-flex h-8 shrink-0 items-center gap-1.5 rounded-lg border border-line bg-surface px-3 text-xs font-semibold text-ink-muted transition-colors hover:border-brand-600 hover:text-brand-800"
            >
              <Download className="size-3.5" aria-hidden="true" />
              Descargar plantilla
            </a>
          </div>

          <div className="grid gap-2 sm:grid-cols-[minmax(0,1fr)_minmax(0,1fr)]">
            <label className="inline-flex h-9 cursor-pointer items-center gap-2 rounded-lg border border-line bg-surface px-3 text-xs text-ink-muted hover:border-brand-600">
              <FileUp className="size-3.5" aria-hidden="true" />
              <span className="truncate">
                {file ? file.name : "Elegir archivo XLSX / CSV / TSV"}
              </span>
              <input
                ref={fileInputRef}
                className="hidden"
                type="file"
                accept=".xlsx,.xlsm,.csv,.tsv,.txt,application/vnd.openxmlformats-officedocument.spreadsheetml.sheet,text/csv,text/tab-separated-values"
                onChange={onFile}
              />
            </label>
            <Field label="Origen (opcional)">
              <input
                className={inputClass}
                placeholder="ej. secretaría académica"
                value={sourceReference}
                onChange={(event) => {
                  setSourceReference(event.target.value);
                  resetResult();
                }}
              />
            </Field>
          </div>

          <div className="flex flex-wrap items-center gap-2">
            <Button
              variant="outline"
              size="sm"
              disabled={!file || busy !== null}
              onClick={() => void run(true)}
            >
              {busy === "preview" ? (
                <Loader2 className="size-3.5 animate-spin" aria-hidden="true" />
              ) : null}
              Revisar archivo
            </Button>
            <Button
              variant="primary"
              size="sm"
              disabled={busy !== null || !canApply}
              onClick={() => void run(false)}
            >
              {busy === "apply" ? (
                <Loader2 className="size-3.5 animate-spin" aria-hidden="true" />
              ) : null}
              Aplicar importación
            </Button>
            <span className="text-[11px] text-ink-faint">
              Nada se modifica hasta aplicar.
            </span>
          </div>

          {notice ? <PreviewNotice tone={notice.tone}>{notice.text}</PreviewNotice> : null}

          {result ? (
            result.errors.length > 0 ? (
              <ul className="grid max-h-48 gap-1 overflow-y-auto rounded-lg border border-danger-line bg-danger-bg px-3 py-2 text-xs text-danger">
                {result.errors.map((issue, index) => (
                  <li key={index}>
                    {issue.row !== null ? <strong>Fila {issue.row}: </strong> : null}
                    {issue.column ? <strong>columna «{issue.column}»: </strong> : null}
                    {issue.message}
                  </li>
                ))}
              </ul>
            ) : (
              <div className="grid gap-2 rounded-lg border border-line bg-surface p-3">
                <span className="text-xs text-ink-muted">
                  {result.changes.length} cambio{result.changes.length === 1 ? "" : "s"} propuesto
                  {result.changes.length === 1 ? "" : "s"}
                </span>
                <ChangeList changes={result.changes} />
                {result.warnings.length > 0 ? (
                  <ul className="grid gap-1 rounded-lg border border-warning-line bg-warning-bg px-3 py-2 text-xs text-warning">
                    {result.warnings.map((warning, index) => (
                      <li key={index}>{warning}</li>
                    ))}
                  </ul>
                ) : null}
              </div>
            )
          ) : null}
        </>
      )}
    </section>
  );
}
