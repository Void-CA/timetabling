import {
  ArrowRight,
  CheckCircle2,
  DoorOpen,
  Plus,
  Download,
  FileSpreadsheet,
  FileUp,
  Loader2,
  RotateCcw,
  Users,
} from "lucide-react";
import { navigate } from "../../app/routes";
import { ChangeList, PreviewNotice } from "../../shared/GenerationPreview";
import { Badge } from "../../ui/Badge";
import { Button } from "../../ui/Button";
import { ConfirmButton } from "../../ui/ConfirmButton";
import { ErrorBanner } from "../../ui/ErrorBanner";
import { Field, inputClass } from "../../ui/Field";
import { PageHeading } from "../../ui/PageHeading";
import { panelClass } from "../../ui/Panel";
import { cx } from "../../ui/cx";
import { useWorkspace } from "../../workspace/WorkspaceContext";
import { ImportPage } from "../academic/pages/ImportPage";
import { datasetEntityMeta, type DatasetIconKind } from "./datasetMeta";
import { useDatasetImport } from "./useDatasetImport";

function DatasetIcon({ kind, className }: { kind: DatasetIconKind; className?: string }) {
  if (kind === "space") {
    return <DoorOpen className={className} aria-hidden="true" />;
  }
  if (kind === "sheet") {
    return <FileSpreadsheet className={className} aria-hidden="true" />;
  }
  return <Users className={className} aria-hidden="true" />;
}

export function DataView({ embedded = false }: { embedded?: boolean } = {}) {
  const { workspace, replaceWorkspace } = useWorkspace();
  const {
    datasets,
    catalogError,
    selected,
    file,
    sourceReference,
    result,
    busy,
    notice,
    fileInputRef,
    selectDataset,
    loadFile,
    updateSourceReference,
    runPreview,
    runApply,
    startNewPeriod,
    startBlank,
  } = useDatasetImport(workspace, replaceWorkspace);

  if (!workspace) return null;

  const selectedMeta = selected ? datasetEntityMeta(workspace, selected.entity) : null;
  const count = selectedMeta?.count ?? null;
  const destination = selectedMeta?.route ?? null;

  return (
    <section className="grid gap-5">
      {!embedded ? (
        <PageHeading
          eyebrow="Datos"
          title="Datos"
          description="Cargá los datos de la oferta desde plantillas o importación avanzada."
        />
      ) : null}

      <section className="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-line bg-surface-soft px-4 py-3">
        <div className="grid gap-0.5">
          <span className="text-xs font-semibold text-ink">¿Preparar una oferta desde cero?</span>
          <span className="text-xs text-ink-muted">
            Podés vaciar los datos actuales y partir de un catálogo sin áreas, materias, demanda,
            grupos ni recursos. Se conserva el calendario predeterminado.
          </span>
        </div>
        <ConfirmButton
          variant="danger"
          size="sm"
          disabled={busy === "blank"}
          onConfirm={() => void startBlank()}
          confirmTitle="Empezar desde cero"
          confirmMessage="Se eliminarán las áreas, materias, demanda, grupos, docentes, espacios y el plan semanal actuales. No se puede deshacer."
          confirmLabel="Empezar de cero"
        >
          {busy === "blank" ? (
            <Loader2 className="size-3.5 animate-spin" aria-hidden="true" />
          ) : (
            <RotateCcw className="size-3.5" aria-hidden="true" />
          )}
          Empezar de cero
        </ConfirmButton>
        <ConfirmButton
          variant="outline"
          size="sm"
          disabled={busy === "newPeriod"}
          onConfirm={() => void startNewPeriod()}
          confirmTitle="Preparar un nuevo período"
          confirmMessage="Se conservarán materias, docentes, espacios, disponibilidad y demanda; se vaciarán los grupos y el plan semanal para planificar el próximo período."
          confirmLabel="Nuevo período"
        >
          {busy === "newPeriod" ? (
            <Loader2 className="size-3.5 animate-spin" aria-hidden="true" />
          ) : (
            <Plus className="size-3.5" aria-hidden="true" />
          )}
          Nuevo período
        </ConfirmButton>
      </section>

      {catalogError ? <ErrorBanner>{catalogError}</ErrorBanner> : null}

      {datasets === null && !catalogError ? (
        <div className={cx(panelClass, "px-5 py-8 text-center text-sm text-ink-muted")}>
          Cargando plantillas…
        </div>
      ) : null}

      {datasets ? (
        <div className="grid gap-3 sm:grid-cols-2">
          {datasets.map((dataset) => {
            const active = dataset.id === selected?.id;
            const meta = datasetEntityMeta(workspace, dataset.entity);
            return (
              <button
                key={dataset.id}
                type="button"
                onClick={() => selectDataset(dataset.id)}
                aria-pressed={active}
                className={cx(
                  "flex items-start gap-3 rounded-2xl border bg-surface p-4 text-left shadow-card transition-colors",
                  active
                    ? "border-brand-600 ring-2 ring-brand-600/15"
                    : "border-line hover:border-brand-600",
                )}
              >
                <span
                  className={cx(
                    "grid size-9 shrink-0 place-items-center rounded-xl",
                    active ? "bg-brand-700 text-white" : "bg-brand-50 text-brand-700",
                  )}
                >
                  <DatasetIcon kind={meta.icon} className="size-4" />
                </span>
                <span className="grid min-w-0 gap-0.5">
                  <span className="text-sm font-semibold text-ink">{dataset.title}</span>
                  <span className="text-xs leading-relaxed text-ink-muted">
                    {dataset.description}
                  </span>
                  <span className="text-[11px] font-medium text-ink-faint">
                    {meta.count === null
                      ? "Conjunto de datos"
                      : `${meta.count} ${meta.plural} cargados`}
                  </span>
                </span>
              </button>
            );
          })}
        </div>
      ) : null}

      {selected ? (
        <section className={cx(panelClass, "grid gap-5 p-5 sm:p-6")}>
          <div className="flex flex-wrap items-start justify-between gap-3">
            <div className="grid gap-1">
              <h3 className="flex items-center gap-2 text-lg font-semibold tracking-tight text-ink">
                <FileSpreadsheet className="size-4 text-brand-700" aria-hidden="true" />
                {selected.title}
              </h3>
              <p className="text-sm leading-relaxed text-ink-muted">{selected.description}</p>
            </div>
            {destination ? (
              <Button variant="ghost" size="sm" onClick={() => navigate(destination)}>
                {count === null ? "Ver vista" : `Ver ${selectedMeta?.plural ?? "registros"} (${count})`}
                <ArrowRight className="size-3.5" aria-hidden="true" />
              </Button>
            ) : null}
          </div>

          <div className="grid gap-5 lg:grid-cols-[minmax(0,1fr)_minmax(0,1fr)]">
            <div className="grid content-start gap-3 rounded-xl border border-line bg-surface-soft p-4">
              <div className="flex items-center gap-2">
                <span className="grid size-6 place-items-center rounded-full bg-brand-700 text-[11px] font-bold text-white">
                  1
                </span>
                <h4 className="text-sm font-semibold text-ink">Descargá y completá la plantilla</h4>
              </div>
              <p className="text-xs leading-relaxed text-ink-muted">
                El archivo Excel ya trae las columnas con sus nombres visibles. Completá una fila
                por{" "}
                {selected.entity === "teacher"
                  ? "docente"
                  : selected.entity === "space"
                    ? "espacio"
                    : "registro"}{" "}
                en la hoja «Datos»; la hoja «Ejemplo» muestra cómo hacerlo.
              </p>
              <div className="flex flex-wrap gap-2">
                <a
                  href={`/api/v1/import/datasets/${selected.id}/template`}
                  className="inline-flex h-9 shrink-0 cursor-pointer items-center justify-center gap-1.5 rounded-lg bg-brand-700 px-3.5 text-sm font-semibold text-white shadow-sm transition-colors hover:bg-brand-800"
                >
                  <Download className="size-4" aria-hidden="true" />
                  Descargar plantilla Excel
                </a>
                <span className="self-center text-[11px] text-ink-faint">
                  {selected.templateFile}
                </span>
              </div>

              <div className="grid gap-2">
                <span className="text-[11px] font-semibold uppercase tracking-[0.1em] text-ink-faint">
                  Columnas de la plantilla
                </span>
                <div className="overflow-hidden rounded-lg border border-line bg-surface">
                  <table className="w-full text-left text-xs">
                    <thead className="bg-surface-soft text-[11px] uppercase tracking-wide text-ink-faint">
                      <tr>
                        <th className="px-3 py-2 font-semibold">Columna</th>
                        <th className="px-3 py-2 font-semibold">Obligatoria</th>
                      </tr>
                    </thead>
                    <tbody>
                      {selected.fields.map((field) => (
                        <tr key={field.label} className="border-t border-line align-top">
                          <td className="px-3 py-2">
                            <div className="font-semibold text-ink">{field.label}</div>
                            <div className="mt-0.5 text-[11px] leading-relaxed text-ink-muted">
                              {field.help}
                            </div>
                          </td>
                          <td className="px-3 py-2">
                            <Badge tone={field.required ? "brand" : "neutral"}>
                              {field.required ? "Sí" : "No"}
                            </Badge>
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              </div>

              {selected.notes.length > 0 ? (
                <ul className="grid gap-1 text-[11px] leading-relaxed text-ink-muted">
                  {selected.notes.map((note, index) => (
                    <li key={index} className="flex gap-1.5">
                      <span className="text-ink-faint">•</span>
                      <span>{note}</span>
                    </li>
                  ))}
                </ul>
              ) : null}
            </div>

            <div className="grid content-start gap-3 rounded-xl border border-line bg-surface-soft p-4">
              <div className="flex items-center gap-2">
                <span className="grid size-6 place-items-center rounded-full bg-brand-700 text-[11px] font-bold text-white">
                  2
                </span>
                <h4 className="text-sm font-semibold text-ink">Subí el archivo completado</h4>
              </div>
              <p className="text-xs leading-relaxed text-ink-muted">
                Acepta la plantilla en Excel (.xlsx) o el mismo esquema en CSV/TSV. Se valida
                antes de mostrar cambios; nada se incorpora hasta que confirmes.
              </p>

              <div className="grid gap-2">
                <input
                  ref={fileInputRef}
                  id={`dataset-file-${selected.id}`}
                  className="block w-full cursor-pointer rounded-lg border border-line bg-surface text-xs text-ink-muted file:mr-3 file:cursor-pointer file:rounded-l-lg file:border-0 file:border-r file:border-line file:bg-brand-50 file:px-3 file:py-2 file:text-xs file:font-semibold file:text-brand-800 hover:border-brand-600"
                  type="file"
                  accept=".xlsx,.xlsm,.csv,.tsv,.txt,application/vnd.openxmlformats-officedocument.spreadsheetml.sheet,text/csv,text/tab-separated-values"
                  onChange={loadFile}
                />
                {file ? (
                  <span className="text-[11px] text-ink-faint">
                    Archivo seleccionado: <strong className="text-ink-muted">{file.name}</strong> (
                    {Math.max(1, Math.round(file.size / 1024))} KB)
                  </span>
                ) : null}
              </div>

              <Field label="Referencia de origen (opcional)">
                <input
                  className={inputClass}
                  placeholder="ej. listado de secretaría académica 2027"
                  value={sourceReference}
                  onChange={(event) => updateSourceReference(event.target.value)}
                />
              </Field>

              <div className="flex flex-wrap items-center gap-2">
                <Button
                  variant="outline"
                  size="md"
                  disabled={!file || busy !== null}
                  onClick={() => void runPreview()}
                >
                  {busy === "preview" ? (
                    <Loader2 className="size-4 animate-spin" aria-hidden="true" />
                  ) : (
                    <FileUp className="size-4" aria-hidden="true" />
                  )}
                  Revisar archivo
                </Button>
                <span className="text-[11px] text-ink-faint">
                  Se muestran los cambios propuestos y los errores por fila.
                </span>
              </div>

              {notice ? <PreviewNotice tone={notice.tone}>{notice.text}</PreviewNotice> : null}
            </div>
          </div>

          {result ? (
            <section className="grid gap-3 rounded-xl border border-line bg-surface p-4">
              <div className="flex flex-wrap items-center justify-between gap-2">
                <div className="flex items-center gap-2">
                  <span className="grid size-6 place-items-center rounded-full bg-brand-700 text-[11px] font-bold text-white">
                    3
                  </span>
                  <h4 className="text-sm font-semibold text-ink">Revisá y aplicá</h4>
                </div>
                {result.applied ? (
                  <Badge tone="success">Aplicada</Badge>
                ) : result.errors.length > 0 ? (
                  <Badge tone="danger">Con errores</Badge>
                ) : (
                  <Badge tone="brand">Previsualización</Badge>
                )}
              </div>

              {result.errors.length > 0 ? (
                <div className="grid gap-2">
                  <p className="text-xs font-semibold text-ink">
                    El archivo tiene {result.errors.length} problema
                    {result.errors.length === 1 ? "" : "s"} para corregir:
                  </p>
                  <ul className="grid max-h-72 gap-1 overflow-y-auto rounded-lg border border-danger-line bg-danger-bg px-3 py-2 text-xs text-danger">
                    {result.errors.map((issue, index) => (
                      <li key={index} className="leading-relaxed">
                        {issue.row !== null ? (
                          <strong>Fila {issue.row}: </strong>
                        ) : null}
                        {issue.column ? (
                          <strong>columna «{issue.column}»: </strong>
                        ) : null}
                        {issue.message}
                      </li>
                    ))}
                  </ul>
                  <p className="text-[11px] text-ink-faint">
                    No se aplicó ningún cambio. Corregí el archivo y volvé a subirlo.
                  </p>
                </div>
              ) : (
                <div className="grid gap-3">
                  <p className="text-xs leading-relaxed text-ink-muted">
                    {result.changes.length === 0
                      ? "Las filas del archivo ya coinciden con los datos actuales."
                      : `Se ${
                          result.changes.length === 1 ? "propone" : "proponen"
                        } ${result.changes.length} cambio${
                          result.changes.length === 1 ? "" : "s"
                        }. Revisá la lista antes de confirmar.`}
                  </p>
                  <ChangeList changes={result.changes} />
                  {result.applied ? (
                    <div className="flex flex-wrap items-center justify-between gap-2 rounded-lg border border-success-line bg-brand-50 px-3 py-2">
                      <span className="flex items-center gap-1.5 text-xs font-semibold text-brand-800">
                        <CheckCircle2 className="size-4" aria-hidden="true" />
                        Cambios aplicados al catálogo y la oferta.
                      </span>
                      {destination ? (
                        <Button variant="soft" size="sm" onClick={() => navigate(destination)}>
                          Ver {selectedMeta?.plural ?? "registros"}
                          <ArrowRight className="size-3.5" aria-hidden="true" />
                        </Button>
                      ) : null}
                    </div>
                  ) : (
                    <div className="flex flex-wrap items-center justify-between gap-2">
                      <span className="text-[11px] text-ink-faint">
                        Cada registro quedará con procedencia (origen, hoja y fila).
                      </span>
                      <Button
                        variant="primary"
                        size="md"
                        disabled={busy !== null || result.changes.length === 0}
                        onClick={() => void runApply()}
                      >
                        {busy === "apply" ? (
                          <Loader2 className="size-4 animate-spin" aria-hidden="true" />
                        ) : null}
                        Aplicar importación
                      </Button>
                    </div>
                  )}
                </div>
              )}

              {result.warnings.length > 0 ? (
                <ul className="grid gap-1 rounded-lg border border-warning-line bg-warning-bg px-3 py-2 text-xs text-warning">
                  {result.warnings.map((warning, index) => (
                    <li key={index}>{warning}</li>
                  ))}
                </ul>
              ) : null}
            </section>
          ) : null}
        </section>
      ) : null}

      <details className="rounded-xl border border-line bg-surface p-4">
        <summary className="cursor-pointer text-sm font-semibold text-ink">
          Importación avanzada (CSV / TSV)
        </summary>
        <p className="mb-3 mt-1 text-xs leading-relaxed text-ink-muted">
          Vía alternativa por tabla para áreas, materias, docentes, espacios y demanda. La carga
          principal es por plantillas.
        </p>
        <ImportPage />
      </details>
    </section>
  );
}
