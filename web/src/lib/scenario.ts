import type { GridRequest, Preset, Scenario } from "../types";
import { timeToMinutes } from "./time";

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

export function toScenario(preset: Preset): Scenario {
  return {
    start: preset.start,
    end: preset.end,
    periodMinutes: preset.periodMinutes,
    groupSize: preset.groupSize,
    lunchPolicy: preset.lunchPolicy,
    lunchWindow: { ...preset.lunchWindow },
    pauses: preset.pauses.map((pause) => ({ ...pause })),
  };
}

export function validateScenario(scenario: Scenario): string | null {
  if (!scenario.start || !scenario.end) {
    return "Completá la hora de inicio y fin.";
  }

  const start = timeToMinutes(scenario.start);
  const end = timeToMinutes(scenario.end);

  if (Number.isNaN(start) || Number.isNaN(end)) {
    return "Las horas deben tener un formato válido.";
  }

  const span = end >= start ? end - start : 24 * 60 - start + end;

  if (span <= 0) {
    return "El fin de la jornada debe ser posterior al inicio.";
  }

  if (scenario.periodMinutes <= 0) {
    return "La duración del período debe ser mayor a cero.";
  }

  if (scenario.groupSize <= 0) {
    return "La cantidad de períodos por grupo debe ser mayor a cero.";
  }

  if (scenario.pauses.some((pause) => pause.minutes <= 0)) {
    return "Cada pausa debe tener una duración mayor a cero.";
  }

  const hasLunch = scenario.pauses.some(
    (pause) => pause.kind === "eatingBreak",
  );
  const lunchRequired =
    scenario.lunchPolicy === "always" ||
    (scenario.lunchPolicy === "requiredFrom6Hours" && span >= 6 * 60);

  if (lunchRequired && !hasLunch) {
    return "Agregá una pausa de almuerzo para cumplir la política.";
  }

  if (hasLunch) {
    if (!scenario.lunchWindow.earliest || !scenario.lunchWindow.latest) {
      return "Completá la ventana de almuerzo.";
    }

    if (
      timeToMinutes(scenario.lunchWindow.earliest) >
      timeToMinutes(scenario.lunchWindow.latest)
    ) {
      return "La ventana de almuerzo tiene un orden inválido.";
    }
  }

  return null;
}
