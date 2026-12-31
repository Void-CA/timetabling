export type AcademicTab = "areas" | "subjects" | "demand" | "offer" | "import";

export const ACADEMIC_TABS: { id: AcademicTab; label: string }[] = [
  { id: "areas", label: "Áreas" },
  { id: "subjects", label: "Materias" },
  { id: "demand", label: "Demanda" },
  { id: "offer", label: "Grupos" },
  { id: "import", label: "Importar" },
];

export const ACADEMIC_TAB_IDS: AcademicTab[] = ACADEMIC_TABS.map((tab) => tab.id);
export const DEFAULT_ACADEMIC_TAB: AcademicTab = "demand";
