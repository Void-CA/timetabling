export type AcademicTab =
  | "areas"
  | "subjects"
  | "plans"
  | "cohorts"
  | "groups"
  | "sections"
  | "import";

export const ACADEMIC_TABS: { id: AcademicTab; label: string }[] = [
  { id: "areas", label: "Áreas" },
  { id: "subjects", label: "Materias" },
  { id: "plans", label: "Planes de estudio" },
  { id: "cohorts", label: "Cohortes" },
  { id: "groups", label: "Grupos" },
  { id: "sections", label: "Secciones" },
  { id: "import", label: "Importar" },
];

export const ACADEMIC_TAB_IDS: AcademicTab[] = ACADEMIC_TABS.map((tab) => tab.id);
export const DEFAULT_ACADEMIC_TAB: AcademicTab = "sections";
