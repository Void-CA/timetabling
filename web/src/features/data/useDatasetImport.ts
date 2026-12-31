import { useEffect, useRef, useState, type ChangeEvent } from "react";
import { blankWorkspace, fetchDatasets, importDataset, newPeriod } from "../../workspace/api";
import type {
  DatasetImportResponse,
  DatasetSchemaDto,
  WorkspaceResponse,
} from "../../workspace/types";

export type DatasetBusy = "preview" | "apply" | "blank" | "newPeriod" | null;

export interface DatasetNotice {
  tone: "neutral" | "danger" | "success";
  text: string;
}

export function useDatasetImport(
  workspace: WorkspaceResponse | null,
  replaceWorkspace: (response: WorkspaceResponse) => void,
) {
  const [datasets, setDatasets] = useState<DatasetSchemaDto[] | null>(null);
  const [catalogError, setCatalogError] = useState<string | null>(null);
  const [selectedId, setSelectedId] = useState("");
  const [file, setFile] = useState<File | null>(null);
  const [sourceReference, setSourceReference] = useState("");
  const [result, setResult] = useState<DatasetImportResponse | null>(null);
  const [busy, setBusy] = useState<DatasetBusy>(null);
  const [notice, setNotice] = useState<DatasetNotice | null>(null);
  const fileInputRef = useRef<HTMLInputElement | null>(null);

  useEffect(() => {
    const controller = new AbortController();
    fetchDatasets(controller.signal)
      .then((catalog) => {
        setDatasets(catalog.datasets);
        setSelectedId((current) => current || catalog.datasets[0]?.id || "");
        setCatalogError(null);
      })
      .catch((cause: unknown) => {
        if (!controller.signal.aborted) {
          setCatalogError(
            cause instanceof Error ? cause.message : "No se pudieron cargar los conjuntos",
          );
        }
      });
    return () => controller.abort();
  }, []);

  const selected = datasets?.find((dataset) => dataset.id === selectedId) ?? datasets?.[0] ?? null;

  const clearFile = () => {
    setFile(null);
    if (fileInputRef.current) fileInputRef.current.value = "";
  };

  const selectDataset = (id: string) => {
    setSelectedId(id);
    clearFile();
    setResult(null);
    setNotice(null);
  };

  const loadFile = (event: ChangeEvent<HTMLInputElement>) => {
    setFile(event.target.files?.[0] ?? null);
    setResult(null);
    setNotice(null);
  };

  const updateSourceReference = (value: string) => {
    setSourceReference(value);
    setResult(null);
    setNotice(null);
  };

  const runAction = async (
    kind: Exclude<DatasetBusy, null>,
    action: () => Promise<void>,
    fallback: string,
  ) => {
    setBusy(kind);
    setNotice(null);
    try {
      await action();
    } catch (cause) {
      setNotice({
        tone: "danger",
        text: cause instanceof Error ? cause.message : fallback,
      });
    } finally {
      setBusy(null);
    }
  };

  const runPreview = async () => {
    if (!workspace || !selected || !file) return;
    await runAction(
      "preview",
      async () => {
        const response = await importDataset({
          datasetId: selected.id,
          file,
          expectedRevision: workspace.revision,
          dryRun: true,
          sourceReference: sourceReference.trim() || null,
        });
        setResult(response);
      },
      "No se pudo revisar el archivo.",
    );
  };

  const runApply = async () => {
    if (!workspace || !selected || !file || !result) return;
    await runAction(
      "apply",
      async () => {
        const response = await importDataset({
          datasetId: selected.id,
          file,
          expectedRevision: workspace.revision,
          dryRun: false,
          sourceReference: sourceReference.trim() || null,
        });
        setResult(response);
        if (response.applied) {
          replaceWorkspace(response.workspace);
          clearFile();
          setNotice({
            tone: "success",
            text: `Importación aplicada: ${response.changes.length} cambio${
              response.changes.length === 1 ? "" : "s"
            }. La procedencia quedó registrada por fila.`,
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
      },
      "No se pudo aplicar la importación.",
    );
  };

  const startNewPeriod = async () => {
    if (!workspace) return;
    await runAction(
      "newPeriod",
      async () => {
        const response = await newPeriod(workspace.revision);
        replaceWorkspace(response);
        setResult(null);
        clearFile();
        setNotice({
          tone: "neutral",
          text: "Se preparó un nuevo período: se conservan catálogo, disponibilidad y demanda; los grupos y el plan semanal quedaron vacíos.",
        });
      },
      "No se pudo preparar el nuevo período.",
    );
  };

  const startBlank = async () => {
    await runAction(
      "blank",
      async () => {
        const response = await blankWorkspace();
        replaceWorkspace(response);
        setResult(null);
        clearFile();
        setNotice({
          tone: "neutral",
          text: "Se creó un catálogo vacío con el calendario predeterminado. Podés empezar cargando docentes, espacios y materias.",
        });
      },
      "No se pudo crear el catálogo vacío.",
    );
  };

  return {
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
  };
}
