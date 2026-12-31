export type CalendarTab = "base" | "week";

export const CALENDAR_TABS: { id: CalendarTab; label: string }[] = [
  { id: "base", label: "Jornada base" },
  { id: "week", label: "Semana" },
];

export const CALENDAR_TAB_IDS: CalendarTab[] = CALENDAR_TABS.map((tab) => tab.id);
export const DEFAULT_CALENDAR_TAB: CalendarTab = "base";
