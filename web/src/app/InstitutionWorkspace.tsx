import { cx } from "../ui/cx";
import { ErrorBanner } from "../ui/ErrorBanner";
import { PageHeading } from "../ui/PageHeading";
import { panelClass } from "../ui/Panel";
import { navigate, useHashRoute } from "./routes";
import { OverviewBento } from "../features/overview/OverviewBento";
import { TopNav } from "./TopNav";
import { AcademicView } from "../features/academic/AcademicView";
import { AnalysisView } from "../features/analysis/AnalysisView";
import { CalendarView } from "../features/calendar/CalendarView";
import { PlanView } from "../features/plan/PlanView";
import { ResourcesView } from "../features/resources/ResourcesView";
import { WorkspaceProvider, useWorkspace } from "../workspace/WorkspaceContext";

export function InstitutionWorkspace() {
  return (
    <WorkspaceProvider>
      <WorkspaceShell />
    </WorkspaceProvider>
  );
}

function WorkspaceShell() {
  const { workspace, loading, resetting, lastSavedAt, error, setName, reset } =
    useWorkspace();
  const route = useHashRoute();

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
          {error ?? "No se encontró el workspace institucional."}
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
      />

      <div className="mx-auto grid w-full max-w-[1400px] gap-5 px-4 py-5 sm:px-6 sm:py-6 lg:px-8">
        {error ? <ErrorBanner>{error}</ErrorBanner> : null}

        <main className="min-w-0">
          {route.page === "overview" ? (
            <section className="grid gap-5">
              <PageHeading
                eyebrow="Resumen"
                title="Semana institucional"
                description="Estado general del modelo, el calendario, los recursos y la planificación."
              />
              <OverviewBento
                workspace={workspace}
                lastSavedAt={lastSavedAt}
                onNavigate={navigate}
              />
            </section>
          ) : null}

          {route.page === "calendar" ? <CalendarView /> : null}

          {route.page === "academic" ? (
            <AcademicView
              tab={route.tab}
              onTabChange={(tab) => navigate({ page: "academic", tab })}
            />
          ) : null}

          {route.page === "resources" ? (
            <ResourcesView
              tab={route.tab}
              onTabChange={(tab) => navigate({ page: "resources", tab })}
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
