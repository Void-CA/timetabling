import type { ApiErrorResponse, GridResponse, Scenario } from "../types";
import { toGridRequest } from "../lib/scenario";

export async function fetchGrid(
  scenario: Scenario,
  signal?: AbortSignal,
): Promise<GridResponse> {
  const response = await fetch("/api/v1/grid", {
    method: "POST",
    headers: {
      "Content-Type": "application/json",
    },
    body: JSON.stringify(toGridRequest(scenario)),
    signal,
  });

  if (!response.ok) {
    const body = (await response.json().catch(() => null)) as
      | ApiErrorResponse
      | null;

    throw new Error(
      body?.error.message ?? `No se pudo calcular la grilla (${response.status})`,
    );
  }

  return (await response.json()) as GridResponse;
}
