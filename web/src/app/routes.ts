import { useEffect, useState } from "react";
import {
  ANALYSIS_TAB_IDS,
  DEFAULT_ANALYSIS_TAB,
  type AnalysisTab,
} from "../features/analysis/tabs";
import {
  CONFIG_TAB_IDS,
  DEFAULT_CONFIG_TAB,
  type ConfigTab,
} from "../features/config/tabs";

export type Page =
  | "overview"
  | "data"
  | "demand"
  | "groups"
  | "plan"
  | "analysis"
  | "config";

export type Route =
  | { page: "overview" }
  | { page: "data" }
  | { page: "demand" }
  | { page: "groups" }
  | { page: "plan" }
  | { page: "analysis"; tab: AnalysisTab }
  | { page: "config"; tab: ConfigTab };

export const DEFAULT_ROUTE: Route = { page: "overview" };

function analysisRoute(requested: string | undefined): Route {
  const normalized = requested === "capacity" ? "availability" : requested;
  const tab = ANALYSIS_TAB_IDS.includes(normalized as AnalysisTab)
    ? (normalized as AnalysisTab)
    : DEFAULT_ANALYSIS_TAB;
  return { page: "analysis", tab };
}

function configRoute(requested: string | undefined): Route {
  const tab = CONFIG_TAB_IDS.includes(requested as ConfigTab)
    ? (requested as ConfigTab)
    : DEFAULT_CONFIG_TAB;
  return { page: "config", tab };
}

export function parseRoute(hash: string): Route {
  const parts = hash
    .replace(/^#\/?/, "")
    .split("/")
    .filter(Boolean);
  const page = parts[0] ?? "overview";

  switch (page) {
    case "data":
      return { page: "data" };
    case "demand":
      return { page: "demand" };
    case "groups":
      return { page: "groups" };
    case "plan":
      return { page: "plan" };
    case "analysis":
      return analysisRoute(parts[1]);
    case "config":
      return configRoute(parts[1]);
    // Compatibilidad con rutas anteriores.
    case "academic":
      if (parts[1] === "offer") return { page: "groups" };
      if (parts[1] === "subjects") return configRoute("subjects");
      if (parts[1] === "areas") return configRoute("areas");
      if (parts[1] === "import") return { page: "data" };
      return { page: "demand" };
    case "spaces":
      return configRoute("spaces");
    case "resources":
      return configRoute("teachers");
    case "calendar":
      return configRoute("calendar");
    default:
      return DEFAULT_ROUTE;
  }
}

export function routeToHash(route: Route): string {
  switch (route.page) {
    case "overview":
      return "#/overview";
    case "data":
      return "#/data";
    case "demand":
      return "#/demand";
    case "groups":
      return "#/groups";
    case "plan":
      return "#/plan";
    case "analysis":
      return `#/analysis/${route.tab}`;
    case "config":
      return `#/config/${route.tab}`;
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
