import { savedAtLabel, storageLabel } from "../lib";
import type { Route } from "../routes";
import type { ValidationDto } from "../types";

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
    <header className="topbar">
      <div className="topbar-brand">
        <p className="eyebrow">Modelo institucional</p>
        <input
          className="topbar-name"
          type="text"
          aria-label="Nombre del workspace"
          value={name}
          onChange={(event) => onNameChange(event.target.value)}
        />
      </div>

      <nav className="topnav" aria-label="Secciones principales">
        {NAV_ITEMS.map((item) => (
          <button
            key={item.page}
            type="button"
            className={route.page === item.page ? "topnav-button active" : "topnav-button"}
            onClick={() => onNavigate(routeForPage(item.page))}
          >
            {item.label}
          </button>
        ))}
      </nav>

      <div className="topbar-status">
        <button
          type="button"
          className={validation.valid ? "badge success clickable" : "badge danger clickable"}
          onClick={() => onNavigate({ page: "analysis", tab: "validation" })}
        >
          {validation.valid ? "Válida" : "Revisar validación"}
        </button>
        <span className="save-state" title="Los cambios se guardan automáticamente">
          {syncing ? "Guardando…" : savedAtLabel(lastSavedAt)}
        </span>
        <span
          className="storage-pill"
          title={
            storage === "sqlite"
              ? "El workspace se persiste en una base SQLite local"
              : "El workspace vive solo en la memoria del servidor"
          }
        >
          {storageLabel(storage)}
        </span>
        <button type="button" className="ghost-button small" disabled={resetting} onClick={onReset}>
          {resetting ? "Reiniciando…" : "Restablecer"}
        </button>
      </div>
    </header>
  );
}
