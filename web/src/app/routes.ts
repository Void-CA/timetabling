import { useEffect, useState } from "react";
import {
  ACADEMIC_TAB_IDS,
  DEFAULT_ACADEMIC_TAB,
  type AcademicTab,
} from "../features/academic/tabs";
import {
  ANALYSIS_TAB_IDS,
  DEFAULT_ANALYSIS_TAB,
  type AnalysisTab,
} from "../features/analysis/tabs";
import {
  CALENDAR_TAB_IDS,
  DEFAULT_CALENDAR_TAB,
  type CalendarTab,
} from "../features/calendar/tabs";
import {
  DEFAULT_RESOURCE_TAB,
  RESOURCE_TAB_IDS,
  type ResourceTab,
} from "../features/resources/tabs";

export type Page =
  | "overview"
  | "data"
  | "calendar"
  | "academic"
  | "spaces"
  | "resources"
  | "plan"
  | "analysis";

export type Route =
  | { page: "overview" }
  | { page: "data" }
  | { page: "calendar"; tab: CalendarTab }
  | { page: "academic"; tab: AcademicTab }
  | { page: "spaces" }
  | { page: "resources"; tab: ResourceTab }
  | { page: "plan" }
  | { page: "analysis"; tab: AnalysisTab };

export const DEFAULT_ROUTE: Route = { page: "overview" };

export function parseRoute(hash: string): Route {
  const parts = hash
    .replace(/^#\/?/, "")
    .split("/")
    .filter(Boolean);
  const page = parts[0] ?? "overview";

  if (page === "data") {
    return { page: "data" };
  }

  if (page === "calendar") {
    const tab = CALENDAR_TAB_IDS.includes(parts[1] as CalendarTab)
      ? (parts[1] as CalendarTab)
      : DEFAULT_CALENDAR_TAB;
    return { page: "calendar", tab };
  }

  if (page === "academic") {
    const tab = ACADEMIC_TAB_IDS.includes(parts[1] as AcademicTab)
      ? (parts[1] as AcademicTab)
      : DEFAULT_ACADEMIC_TAB;
    return { page: "academic", tab };
  }

  if (page === "spaces") {
    return { page: "spaces" };
  }

  if (page === "resources") {
    const tab = RESOURCE_TAB_IDS.includes(parts[1] as ResourceTab)
      ? (parts[1] as ResourceTab)
      : DEFAULT_RESOURCE_TAB;
    return { page: "resources", tab };
  }

  if (page === "plan") {
    return { page: "plan" };
  }

  if (page === "analysis") {
    const requested = parts[1] === "capacity" ? "availability" : parts[1];
    const tab = ANALYSIS_TAB_IDS.includes(requested as AnalysisTab)
      ? (requested as AnalysisTab)
      : DEFAULT_ANALYSIS_TAB;
    return { page: "analysis", tab };
  }

  return DEFAULT_ROUTE;
}

export function routeToHash(route: Route): string {
  switch (route.page) {
    case "overview":
      return "#/overview";
    case "data":
      return "#/data";
    case "spaces":
      return "#/spaces";
    case "calendar":
    case "academic":
    case "resources":
    case "analysis":
      return `#/${route.page}/${route.tab}`;
    case "plan":
      return "#/plan";
  }
}

export function navigate(route: Route) {
  const hash = routeToHash(route);
  if (window.location.hash !== hash) {
    window.location.hash = hash;
  }
}

export function useHashRoute(): Route {
  const [route, setRoute] = useState<Route>(() => parseRoute(window.location.hash));

  useEffect(() => {
    const onChange = () => setRoute(parseRoute(window.location.hash));
    window.addEventListener("hashchange", onChange);
    return () => window.removeEventListener("hashchange", onChange);
  }, []);

  return route;
}
