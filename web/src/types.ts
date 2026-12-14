export type PauseKind = "break" | "eatingBreak";

export type BlockKind = "academic" | PauseKind | "unavailable";

export type LunchPolicy = "always" | "requiredFrom6Hours" | "optional";

export interface PauseStartWindow {
  earliest: string;
  latest: string;
}

export interface Pause {
  kind: PauseKind;
  minutes: number;
}

export interface Scenario {
  start: string;
  end: string;
  periodMinutes: number;
  groupSize: number;
  lunchPolicy: LunchPolicy;
  lunchWindow: PauseStartWindow;
  pauses: Pause[];
}

export interface Preset extends Scenario {
  id: string;
  name: string;
}

export interface PauseRequest extends Pause {
  startWindow?: PauseStartWindow;
}

export interface GridRequest {
  start: string;
  end: string;
  periodMinutes: number;
  groupSize: number;
  lunchPolicy: LunchPolicy;
  pauses: PauseRequest[];
}

export interface BlockDto {
  start: string;
  end: string;
  kind: BlockKind;
  minutes: number;
}

export interface GridReportDto {
  totalSpanMinutes: number;
  academicCapacityMinutes: number;
  utilization: number;
  breakMinutes: number;
  eatingBreakMinutes: number;
  unavailableMinutes: number;
  academicBlocks: number;
  capacityWindows: number;
}

export interface GridResponse {
  blocks: BlockDto[];
  report: GridReportDto;
}

export interface ApiErrorResponse {
  error: {
    code: string;
    message: string;
    field?: string;
  };
}
