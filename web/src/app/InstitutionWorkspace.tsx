import { useEffect } from "react";
import { cx } from "../ui/cx";
import { Button } from "../ui/Button";
import { ErrorBanner } from "../ui/ErrorBanner";
import { PageHeading } from "../ui/PageHeading";
import { panelClass } from "../ui/Panel";
import { navigate, useHashRoute } from "./routes";
import { OverviewBento } from "../features/overview/OverviewBento";
import { TopNav } from "./TopNav";
import { DemandPage } from "../features/academic/pages/DemandPage";
import { OfferPage } from "../features/academic/pages/OfferPage";
import { AnalysisView } from "../features/analysis/AnalysisView";
import { ConfigView } from "../features/config/ConfigView";
import { DataView } from "../features/data/DataView";
import { PlanView } from "../features/plan/PlanView";
import { WorkspaceProvider, useWorkspace } from "../workspace/WorkspaceContext";

export function InstitutionWorkspace() {
  return (
    <WorkspaceProvider>
      <WorkspaceShell />
    </WorkspaceProvider>
  );
}

function WorkspaceShell() {
  const {
    workspace,
    loading,
    resetting,
    lastSavedAt,
    syncing,
    reloading,
    canUndo,
    undo,
    reload,
    error,
    setName,
    reset,
  } = useWorkspace();
  const route = useHashRoute();

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (!(event.metaKey || event.ctrlKey) || event.shiftKey) return;
      if (event.key.toLowerCase() !== "z") return;
      const target = event.target as HTMLElement | null;
      if (
        target &&
        (target.tagName === "INPUT" ||
          target.tagName === "TEXTAREA" ||
          target.tagName === "SELECT" ||
          target.isContentEditable)
      ) {
        return;
      }
      event.preventDefault();
      undo();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [undo]);

  if (loading) {
    return (
      <div className="mx-auto grid min-h-[60vh] w-full max-w-3xl place-items-center px-4">
        <div className={cx(panelClass, "w-full px-6 py-10 text-center text-sm text-ink-muted")}>
          Cargando workspace…
        </div>
      </div>
    );
  }

  if (!workspace) {
    return (
      <div className="mx-auto grid min-h-[60vh] w-full max-w-3xl place-items-center px-4">
        <div className={cx(panelClass, "w-full px-6 py-10 text-center text-sm text-ink-muted")}>
          {error ?? "No se encontró la oferta."}
        </div>
      </div>
    );
  }

  return (
    <div className="min-h-screen">
      <TopNav
        route={route}
        onNavigate={navigate}
        name={workspace.name}
        onNameChange={setName}
        resetting={resetting}
        onReset={reset}
        syncing={syncing}
        lastSavedAt={lastSavedAt}
        saveError={error}
        canUndo={canUndo}
        onUndo={undo}
      />

      <div className="mx-auto grid w-full max-w-[1400px] gap-5 px-4 py-5 sm:px-6 sm:py-6 lg:px-8">
        {error ? (
          <ErrorBanner>
            <div className="flex flex-wrap items-center justify-between gap-3">
              <span>{error}</span>
              <Button variant="outline" size="sm" disabled={reloading} onClick={reload}>
                {reloading ? "Recargando…" : "Recargar del servidor"}
              </Button>
            </div>
          </ErrorBanner>
        ) : null}

        <main className="min-w-0">
          {route.page === "overview" ? (
            <section className="grid gap-5">
              <PageHeading
                eyebrow="Resumen"
                title="Oferta ULSA"
                description="Estado de la demanda, los grupos, el plan semanal y la exportación."
              />
              <OverviewBento
                workspace={workspace}
                lastSavedAt={lastSavedAt}
                onNavigate={navigate}
              />
            </section>
          ) : null}

          {route.page === "data" ? <DataView /> : null}

          {route.page === "demand" ? <DemandPage /> : null}

          {route.page === "groups" ? <OfferPage /> : null}

          {route.page === "config" ? (
            <ConfigView
              tab={route.tab}
              onTabChange={(tab) => navigate({ page: "config", tab })}
            />
          ) : null}

          {route.page === "plan" ? <PlanView /> : null}

          {route.page === "analysis" ? (
            <AnalysisView
              tab={route.tab}
              onTabChange={(tab) => navigate({ page: "analysis", tab })}
            />
          ) : null}
        </main>
      </div>
    </div>
  );
}
