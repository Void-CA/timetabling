import { useEffect, useState } from "react";

export type Page = "overview" | "calendar" | "academic" | "resources" | "plan" | "analysis";

export type AcademicTab = "areas" | "subjects" | "cohorts" | "groups" | "sections";
export type ResourceTab = "spaces" | "teachers";
export type AnalysisTab =
  | "overview"
  | "validation"
  | "coverage"
  | "load"
  | "utilization"
  | "capacity";

export type Route =
  | { page: "overview" }
  | { page: "calendar" }
  | { page: "academic"; tab: AcademicTab }
  | { page: "resources"; tab: ResourceTab }
  | { page: "plan" }
  | { page: "analysis"; tab: AnalysisTab };

const ACADEMIC_TABS: AcademicTab[] = [
  "areas",
  "subjects",
  "cohorts",
  "groups",
  "sections",
];
const RESOURCE_TABS: ResourceTab[] = ["spaces", "teachers"];
const ANALYSIS_TABS: AnalysisTab[] = [
  "overview",
  "validation",
  "coverage",
  "load",
  "utilization",
  "capacity",
];

export const DEFAULT_ROUTE: Route = { page: "overview" };

export function parseRoute(hash: string): Route {
  const parts = hash
    .replace(/^#\/?/, "")
    .split("/")
    .filter(Boolean);
  const page = parts[0] ?? "overview";

  if (page === "calendar") {
    return { page: "calendar" };
  }

  if (page === "academic") {
    const tab = ACADEMIC_TABS.includes(parts[1] as AcademicTab)
      ? (parts[1] as AcademicTab)
      : "sections";
    return { page: "academic", tab };
  }

  if (page === "resources") {
    const tab = RESOURCE_TABS.includes(parts[1] as ResourceTab)
      ? (parts[1] as ResourceTab)
      : "spaces";
    return { page: "resources", tab };
  }

  if (page === "plan") {
    return { page: "plan" };
  }

  if (page === "analysis") {
    const tab = ANALYSIS_TABS.includes(parts[1] as AnalysisTab)
      ? (parts[1] as AnalysisTab)
      : "overview";
    return { page: "analysis", tab };
  }

  return DEFAULT_ROUTE;
}

export function routeToHash(route: Route): string {
  switch (route.page) {
    case "overview":
      return "#/overview";
    case "calendar":
      return "#/calendar";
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
