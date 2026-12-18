import type {
  ApiErrorResponse,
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

  if (!response.ok) {
    throw await parseError(response, "No se pudo cargar el workspace");
  }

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

  if (!response.ok) {
    throw await parseError(response, "No se pudo guardar el workspace");
  }

  return (await response.json()) as WorkspaceResponse;
}

export async function resetWorkspace(signal?: AbortSignal): Promise<WorkspaceResponse> {
  const response = await fetch("/api/v1/workspace/reset", {
    method: "POST",
    signal,
  });

  if (!response.ok) {
    throw await parseError(response, "No se pudo reiniciar el workspace");
  }

  return (await response.json()) as WorkspaceResponse;
}

export async function generateGroups(request: {
  expectedRevision: number;
  maxGroupSize: number;
  groupCounts: Record<string, number>;
  dryRun: boolean;
}): Promise<GenerationResponse> {
  const response = await fetch("/api/v1/workspace/generate/groups", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(request),
  });

  if (!response.ok) {
    throw await parseError(response, "No se pudieron generar los grupos");
  }

  return (await response.json()) as GenerationResponse;
}

export async function generateSections(request: {
  expectedRevision: number;
  dryRun: boolean;
}): Promise<GenerationResponse> {
  const response = await fetch("/api/v1/workspace/generate/sections", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(request),
  });

  if (!response.ok) {
    throw await parseError(response, "No se pudieron generar las secciones");
  }

  return (await response.json()) as GenerationResponse;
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

  if (!response.ok) {
    throw await parseError(response, "No se pudo importar la tabla");
  }

  return (await response.json()) as ImportResponse;
}
