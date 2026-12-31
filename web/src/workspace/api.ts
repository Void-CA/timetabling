import type {
  ApiErrorResponse,
  DatasetCatalogDto,
  DatasetImportResponse,
  GenerationResponse,
  ImportResponse,
  WorkspaceResponse,
  WorkspaceUpdateRequest,
} from "./types";

async function parseError(response: Response, fallback: string): Promise<Error> {
  const body = (await response.json().catch(() => null)) as ApiErrorResponse | null;
  return new Error(body?.error.message ?? `${fallback} (${response.status})`);
}

export async function fetchWorkspace(signal?: AbortSignal): Promise<WorkspaceResponse> {
  const response = await fetch("/api/v1/workspace", { signal });
  if (!response.ok) throw await parseError(response, "No se pudo cargar el workspace");
  return (await response.json()) as WorkspaceResponse;
}

export async function saveWorkspace(
  request: WorkspaceUpdateRequest,
  signal?: AbortSignal,
): Promise<WorkspaceResponse> {
  const response = await fetch("/api/v1/workspace", {
    method: "PUT",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(request),
    signal,
  });
  if (!response.ok) throw await parseError(response, "No se pudo guardar el workspace");
  return (await response.json()) as WorkspaceResponse;
}

export async function resetWorkspace(signal?: AbortSignal): Promise<WorkspaceResponse> {
  const response = await fetch("/api/v1/workspace/reset", { method: "POST", signal });
  if (!response.ok) throw await parseError(response, "No se pudo reiniciar el workspace");
  return (await response.json()) as WorkspaceResponse;
}

export async function blankWorkspace(signal?: AbortSignal): Promise<WorkspaceResponse> {
  const response = await fetch("/api/v1/workspace/blank", { method: "POST", signal });
  if (!response.ok) throw await parseError(response, "No se pudo crear el catálogo vacío");
  return (await response.json()) as WorkspaceResponse;
}

export async function fetchDatasets(signal?: AbortSignal): Promise<DatasetCatalogDto> {
  const response = await fetch("/api/v1/import/datasets", { signal });
  if (!response.ok) throw await parseError(response, "No se pudieron cargar los conjuntos de datos");
  return (await response.json()) as DatasetCatalogDto;
}

export async function importDataset(request: {
  datasetId: string;
  file: File;
  expectedRevision: number;
  dryRun: boolean;
  sourceReference: string | null;
}): Promise<DatasetImportResponse> {
  const params = new URLSearchParams({
    expectedRevision: String(request.expectedRevision),
    dryRun: String(request.dryRun),
  });
  if (request.file.name.trim()) params.set("fileName", request.file.name);
  if (request.sourceReference) params.set("sourceReference", request.sourceReference);
  const response = await fetch(
    `/api/v1/workspace/dataset-imports/${request.datasetId}?${params.toString()}`,
    {
      method: "POST",
      headers: { "Content-Type": request.file.type || "application/octet-stream" },
      body: request.file,
    },
  );
  if (!response.ok) throw await parseError(response, "No se pudo importar el archivo");
  return (await response.json()) as DatasetImportResponse;
}

export async function generateGroups(request: {
  expectedRevision: number;
  dryRun: boolean;
}): Promise<GenerationResponse> {
  const response = await fetch("/api/v1/workspace/generate/groups", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(request),
  });
  if (!response.ok) throw await parseError(response, "No se pudieron generar los grupos");
  return (await response.json()) as GenerationResponse;
}

export async function newPeriod(expectedRevision: number): Promise<WorkspaceResponse> {
  const response = await fetch("/api/v1/workspace/new-period", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ expectedRevision }),
  });
  if (!response.ok) throw await parseError(response, "No se pudo preparar el nuevo período");
  return (await response.json()) as WorkspaceResponse;
}

export async function assignSchedule(request: {
  expectedRevision: number;
  dryRun: boolean;
}): Promise<GenerationResponse> {
  const response = await fetch("/api/v1/workspace/assign", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(request),
  });
  if (!response.ok) throw await parseError(response, "No se pudo asignar las sesiones");
  return (await response.json()) as GenerationResponse;
}

export async function downloadOffer(): Promise<Blob> {
  const response = await fetch("/api/v1/workspace/offer.xlsx");
  if (!response.ok) throw await parseError(response, "No se pudo exportar la oferta");
  return await response.blob();
}

export async function downloadOfferFile(fileName = "oferta-ulsa.xlsx"): Promise<void> {
  const blob = await downloadOffer();
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = fileName;
  anchor.click();
  URL.revokeObjectURL(url);
}

export async function importTable(request: {
  expectedRevision: number;
  target: string;
  format: string;
  content: string;
  dryRun: boolean;
  sourceReference: string | null;
}): Promise<ImportResponse> {
  const response = await fetch("/api/v1/workspace/import", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(request),
  });
  if (!response.ok) throw await parseError(response, "No se pudo importar la tabla");
  return (await response.json()) as ImportResponse;
}
