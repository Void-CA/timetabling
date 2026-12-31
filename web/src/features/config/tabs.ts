export type ConfigTab = "academic" | "teachers" | "spaces" | "calendar";

export const CONFIG_TABS: { id: ConfigTab; label: string }[] = [
  { id: "academic", label: "Académico" },
  { id: "teachers", label: "Docentes" },
  { id: "spaces", label: "Espacios" },
  { id: "calendar", label: "Calendario" },
];

export const CONFIG_TAB_IDS: ConfigTab[] = CONFIG_TABS.map((tab) => tab.id);
export const DEFAULT_CONFIG_TAB: ConfigTab = "academic";
