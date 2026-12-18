export type AnalysisTab =
  | "overview"
  | "validation"
  | "coverage"
  | "load"
  | "utilization"
  | "availability";

export const ANALYSIS_TABS: { id: AnalysisTab; label: string }[] = [
  { id: "overview", label: "Resumen" },
  { id: "validation", label: "Validación" },
  { id: "coverage", label: "Cobertura" },
  { id: "load", label: "Carga docente" },
  { id: "utilization", label: "Utilización" },
  { id: "availability", label: "Disponibilidad" },
];

export const ANALYSIS_TAB_IDS: AnalysisTab[] = ANALYSIS_TABS.map((tab) => tab.id);
export const DEFAULT_ANALYSIS_TAB: AnalysisTab = "overview";
