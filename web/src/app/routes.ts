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
import { OFFER_STEP_IDS, type OfferStep } from "../features/offer/steps";

export type Page = "offer" | "analysis" | "config";

export type Route =
  | { page: "offer"; step?: OfferStep }
  | { page: "analysis"; tab: AnalysisTab }
  | { page: "config"; tab: ConfigTab };

export const DEFAULT_ROUTE: Route = { page: "offer" };

function analysisRoute(requested: string | undefined): Route {
  const normalized = requested === "capacity" ? "availability" : requested;
  const tab = ANALYSIS_TAB_IDS.includes(normalized as AnalysisTab)
    ? (normalized as AnalysisTab)
    : DEFAULT_ANALYSIS_TAB;
  return { page: "analysis", tab };
}

function configRoute(requested: string | undefined): Route {
  const normalized =
    requested === "subjects" || requested === "areas" ? "academic" : requested;
  const tab = CONFIG_TAB_IDS.includes(normalized as ConfigTab)
    ? (normalized as ConfigTab)
    : DEFAULT_CONFIG_TAB;
  return { page: "config", tab };
}

function offerRoute(requested: string | undefined): Route {
  if (!requested) return { page: "offer" };
  return OFFER_STEP_IDS.includes(requested as OfferStep)
    ? { page: "offer", step: requested as OfferStep }
    : { page: "offer" };
}

export function parseRoute(hash: string): Route {
  const parts = hash
    .replace(/^#\/?/, "")
    .split("/")
    .filter(Boolean);
  const page = parts[0] ?? "offer";

  switch (page) {
    case "offer":
      return offerRoute(parts[1]);
    case "analysis":
      return analysisRoute(parts[1]);
    case "config":
      return configRoute(parts[1]);
    // Compatibilidad con rutas anteriores.
    case "overview":
      return { page: "offer" };
    case "data":
      return configRoute("data");
    case "demand":
      return { page: "offer", step: "demand" };
    case "groups":
      return { page: "offer", step: "groups" };
    case "plan":
      return { page: "offer", step: "schedule" };
    case "academic":
      if (parts[1] === "offer") return { page: "offer", step: "groups" };
      if (parts[1] === "subjects" || parts[1] === "areas") return configRoute("academic");
      if (parts[1] === "import") return configRoute("data");
      return { page: "offer", step: "demand" };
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
    case "offer":
      return route.step ? `#/offer/${route.step}` : "#/offer";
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
