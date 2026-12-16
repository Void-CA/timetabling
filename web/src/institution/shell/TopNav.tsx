import { AlertTriangle, CalendarDays, CheckCircle2, RotateCcw } from "lucide-react";
import { savedAtLabel, storageLabel } from "../lib";
import type { Route } from "../routes";
import type { ValidationDto } from "../types";
import { badgeClass } from "../../ui/Badge";
import { Button } from "../../ui/Button";
import { cx } from "../../ui/cx";

interface TopNavProps {
  route: Route;
  onNavigate: (route: Route) => void;
  name: string;
  onNameChange: (name: string) => void;
  syncing: boolean;
  resetting: boolean;
  lastSavedAt: Date | null;
  storage: string;
  onReset: () => void;
  validation: ValidationDto;
}

const NAV_ITEMS: { page: Route["page"]; label: string }[] = [
  { page: "overview", label: "Resumen" },
  { page: "calendar", label: "Calendario" },
  { page: "academic", label: "Académico" },
  { page: "resources", label: "Recursos" },
  { page: "plan", label: "Plan semanal" },
  { page: "analysis", label: "Análisis" },
];

function routeForPage(page: Route["page"]): Route {
  switch (page) {
    case "overview":
      return { page: "overview" };
    case "calendar":
      return { page: "calendar" };
    case "academic":
      return { page: "academic", tab: "sections" };
    case "resources":
      return { page: "resources", tab: "spaces" };
    case "plan":
      return { page: "plan" };
    case "analysis":
      return { page: "analysis", tab: "overview" };
  }
}

export function TopNav({
  route,
  onNavigate,
  name,
  onNameChange,
  syncing,
  resetting,
  lastSavedAt,
  storage,
  onReset,
  validation,
}: TopNavProps) {
  return (
    <header className="border-b border-line bg-surface/90 backdrop-blur-md lg:sticky lg:top-0 lg:z-30">
      <div className="mx-auto flex w-full max-w-[1400px] flex-wrap items-center gap-x-5 gap-y-2.5 px-4 py-2.5 sm:px-6 lg:px-8">
        <div className="flex min-w-0 items-center gap-2.5">
          <span className="grid size-9 shrink-0 place-items-center rounded-xl bg-brand-700 text-white shadow-sm">
            <CalendarDays className="size-[18px]" aria-hidden="true" />
          </span>
          <div className="grid min-w-0 gap-0">
            <span className="text-[10px] font-semibold uppercase leading-4 tracking-[0.16em] text-brand-600">
              Modelo institucional
            </span>
            <input
              className="-ml-1.5 w-48 max-w-[45vw] truncate rounded-md border border-transparent bg-transparent px-1.5 py-0.5 text-sm font-semibold text-ink transition-colors hover:border-line hover:bg-surface-soft focus:border-brand-600 focus:bg-surface focus:outline-none focus:ring-2 focus:ring-brand-600/15"
              type="text"
              aria-label="Nombre del workspace"
              value={name}
              onChange={(event) => onNameChange(event.target.value)}
            />
          </div>
        </div>

        <nav
          className="flex w-full min-w-0 flex-nowrap items-center gap-1 overflow-x-auto pb-0.5 lg:mx-auto lg:w-auto lg:flex-wrap lg:overflow-visible lg:pb-0"
          aria-label="Secciones principales"
        >
          {NAV_ITEMS.map((item) => (
            <Button
              key={item.page}
              variant={route.page === item.page ? "primary" : "ghost"}
              size="sm"
              aria-current={route.page === item.page ? "page" : undefined}
              onClick={() => onNavigate(routeForPage(item.page))}
            >
              {item.label}
            </Button>
          ))}
        </nav>

        <div className="flex flex-nowrap items-center gap-2">
          <button
            type="button"
            className={cx(
              badgeClass(validation.valid ? "success" : "danger"),
              "cursor-pointer transition-[filter] hover:brightness-95",
            )}
            onClick={() => onNavigate({ page: "analysis", tab: "validation" })}
          >
            {validation.valid ? (
              <CheckCircle2 className="size-3.5" aria-hidden="true" />
            ) : (
              <AlertTriangle className="size-3.5" aria-hidden="true" />
            )}
            {validation.valid ? "Semana válida" : "Revisar validación"}
          </button>
          <span
            className="inline-flex items-center gap-1.5 whitespace-nowrap text-xs text-ink-faint"
            title="Los cambios se guardan automáticamente"
            aria-label={syncing ? "Guardando…" : savedAtLabel(lastSavedAt)}
          >
            <span
              className={cx(
                "size-1.5 rounded-full",
                syncing ? "bg-warning motion-safe:animate-pulse" : "bg-brand-600",
              )}
              aria-hidden="true"
            />
            <span className="hidden sm:inline">
              {syncing ? "Guardando…" : savedAtLabel(lastSavedAt)}
            </span>
          </span>
          <span
            className="hidden whitespace-nowrap rounded-full border border-line bg-surface-soft px-2.5 py-1 text-[11px] font-medium text-ink-muted sm:inline"
            title={
              storage === "sqlite"
                ? "El workspace se persiste en una base SQLite local"
                : "El workspace vive solo en la memoria del servidor"
            }
          >
            {storageLabel(storage)}
          </span>
          <Button variant="outline" size="sm" disabled={resetting} onClick={onReset}>
            <RotateCcw className="size-3.5" aria-hidden="true" />
            {resetting ? "Reiniciando…" : "Restablecer"}
          </Button>
        </div>
      </div>
    </header>
  );
}
