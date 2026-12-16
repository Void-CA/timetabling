import { navigate, useHashRoute } from "./routes";
import { OverviewBento } from "./shell/OverviewBento";
import { TopNav } from "./shell/TopNav";
import { AcademicView } from "./views/AcademicView";
import { AnalysisView } from "./views/AnalysisView";
import { CalendarView } from "./views/CalendarView";
import { PlanView } from "./views/PlanView";
import { ResourcesView } from "./views/ResourcesView";
import { WorkspaceProvider, useWorkspace } from "./WorkspaceContext";

export function InstitutionWorkspace() {
  return (
    <WorkspaceProvider>
      <WorkspaceShell />
    </WorkspaceProvider>
  );
}

function WorkspaceShell() {
  const { workspace, loading, syncing, resetting, lastSavedAt, error, setName, reset } =
    useWorkspace();
  const route = useHashRoute();

  if (loading) {
    return <div className="panel empty-state">Cargando workspace…</div>;
  }

  if (!workspace) {
    return (
      <div className="panel empty-state">
        {error ?? "No se encontró el workspace institucional."}
      </div>
    );
  }

  return (
    <div className="workspace-page">
      <TopNav
        route={route}
        onNavigate={navigate}
        name={workspace.name}
        onNameChange={setName}
        syncing={syncing}
        resetting={resetting}
        lastSavedAt={lastSavedAt}
        storage={workspace.storage}
        onReset={reset}
        validation={workspace.results.validation}
      />

      {error ? (
        <div className="error-banner" role="alert">
          {error}
        </div>
      ) : null}

      <main className="workspace-content">
        {route.page === "overview" ? (
          <section className="page-section">
            <div className="page-heading">
              <div>
                <p className="eyebrow">Resumen</p>
                <h2>Semana institucional</h2>
                <p className="muted">
                  Estado general del modelo, el calendario, los recursos y la planificación.
                </p>
              </div>
            </div>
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
  );
}
