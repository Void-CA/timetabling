export type ResourceTab = "spaces" | "teachers";

export const RESOURCE_TABS: { id: ResourceTab; label: string }[] = [
  { id: "spaces", label: "Espacios" },
  { id: "teachers", label: "Docentes" },
];

export const RESOURCE_TAB_IDS: ResourceTab[] = RESOURCE_TABS.map((tab) => tab.id);
export const DEFAULT_RESOURCE_TAB: ResourceTab = "spaces";
