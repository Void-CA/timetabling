import type {
  ApiErrorResponse,
  GridRequest,
  GridResponse,
  Scenario,
} from "../types";

export async function fetchGrid(
  scenario: Scenario,
  signal?: AbortSignal,
): Promise<GridResponse> {
  const request: GridRequest = {
    start: scenario.start,
    end: scenario.end,
    periodMinutes: scenario.periodMinutes,
    groupSize: scenario.groupSize,
    lunchPolicy: scenario.lunchPolicy,
    pauses: scenario.pauses.map((pause) =>
      pause.kind === "eatingBreak"
        ? { ...pause, startWindow: scenario.lunchWindow }
        : pause,
    ),
  };

  const response = await fetch("/api/v1/grid", {
    method: "POST",
    headers: {
      "Content-Type": "application/json",
    },
    body: JSON.stringify(request),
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
