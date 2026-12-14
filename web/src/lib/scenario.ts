import type { GridRequest, Scenario } from "../types";

export function toGridRequest(scenario: Scenario): GridRequest {
  return {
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
}
