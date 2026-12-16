export type AcademicTab = "areas" | "subjects" | "cohorts" | "groups" | "sections";

export const ACADEMIC_TABS: { id: AcademicTab; label: string }[] = [
  { id: "areas", label: "Áreas" },
  { id: "subjects", label: "Materias" },
  { id: "cohorts", label: "Cohortes" },
  { id: "groups", label: "Grupos" },
  { id: "sections", label: "Secciones" },
];

export const ACADEMIC_TAB_IDS: AcademicTab[] = ACADEMIC_TABS.map((tab) => tab.id);
export const DEFAULT_ACADEMIC_TAB: AcademicTab = "sections";
