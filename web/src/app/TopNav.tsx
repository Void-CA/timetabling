import { AlertTriangle, Check, Loader2, RotateCcw, Undo2 } from "lucide-react";
import type { Route } from "./routes";
import { BrandMark } from "../ui/BrandMark";
import { Button } from "../ui/Button";
import { ConfirmButton } from "../ui/ConfirmButton";
import { savedAtLabel } from "../workspace/format";

interface TopNavProps {
  route: Route;
  onNavigate: (route: Route) => void;
  name: string;
  onNameChange: (name: string) => void;
  resetting: boolean;
  onReset: () => void;
  syncing: boolean;
  lastSavedAt: Date | null;
  saveError: string | null;
  canUndo: boolean;
  onUndo: () => void;
}

const NAV_ITEMS: { page: Route["page"]; label: string }[] = [
  { page: "overview", label: "Resumen" },
  { page: "data", label: "Datos" },
  { page: "calendar", label: "Calendario" },
  { page: "academic", label: "Oferta" },
  { page: "spaces", label: "Espacios" },
  { page: "resources", label: "Recursos" },
  { page: "plan", label: "Plan semanal" },
  { page: "analysis", label: "Análisis" },
];

function routeForPage(page: Route["page"]): Route {
  switch (page) {
    case "overview":
      return { page: "overview" };
    case "data":
      return { page: "data" };
    case "calendar":
      return { page: "calendar", tab: "base" };
    case "academic":
      return { page: "academic", tab: "demand" };
    case "spaces":
      return { page: "spaces" };
    case "resources":
      return { page: "resources", tab: "teachers" };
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
  resetting,
  onReset,
  syncing,
  lastSavedAt,
  saveError,
  canUndo,
  onUndo,
}: TopNavProps) {
  return (
    <header className="border-b border-line bg-surface/90 backdrop-blur-md lg:sticky lg:top-0 lg:z-30">
      <div className="mx-auto flex w-full max-w-[1400px] flex-wrap items-center gap-x-5 gap-y-2.5 px-4 py-2.5 sm:px-6 lg:px-8">
        <div className="flex min-w-0 items-center gap-2.5">
          <span className="grid size-9 shrink-0 place-items-center rounded-xl bg-brand-700 text-white shadow-sm">
            <BrandMark className="size-5" />
          </span>
          <div className="grid min-w-0 gap-0">
            <span className="text-[10px] font-semibold uppercase leading-4 tracking-[0.16em] text-brand-600">
              Oferta ULSA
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
          <Button
            variant="ghost"
            size="iconSm"
            disabled={!canUndo}
            onClick={onUndo}
            aria-label="Deshacer último cambio"
            title="Deshacer último cambio (Ctrl+Z)"
          >
            <Undo2 className="size-3.5" aria-hidden="true" />
          </Button>

          <span
            className="hidden items-center gap-1 text-[11px] text-ink-faint sm:inline-flex"
            aria-live="polite"
          >
            {saveError ? (
              <span className="inline-flex items-center gap-1 text-danger">
                <AlertTriangle className="size-3.5" aria-hidden="true" />
                Error al guardar
              </span>
            ) : syncing ? (
              <span className="inline-flex items-center gap-1 text-ink-muted">
                <Loader2 className="size-3.5 animate-spin" aria-hidden="true" />
                Guardando…
              </span>
            ) : (
              <span className="inline-flex items-center gap-1">
                <Check className="size-3.5 text-brand-600" aria-hidden="true" />
                {savedAtLabel(lastSavedAt)}
              </span>
            )}
          </span>

          <ConfirmButton
            variant="outline"
            size="sm"
            disabled={resetting}
            onConfirm={onReset}
            confirmTitle="Restablecer workspace"
            confirmMessage="Se reemplazarán todos los datos del modelo y del plan semanal por el seed de ejemplo de ULSA. Esta acción no se puede deshacer."
            confirmLabel="Restablecer"
          >
            <RotateCcw className="size-3.5" aria-hidden="true" />
            {resetting ? "Reiniciando…" : "Restablecer"}
          </ConfirmButton>
        </div>
      </div>
    </header>
  );
}
