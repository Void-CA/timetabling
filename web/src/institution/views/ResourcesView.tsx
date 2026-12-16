import { SpacesPage } from "../pages/resources/SpacesPage";
import { TeachersPage } from "../pages/resources/TeachersPage";
import type { ResourceTab } from "../routes";
import { Subnav } from "../shared/Subnav";

interface ResourcesViewProps {
  tab: ResourceTab;
  onTabChange: (tab: ResourceTab) => void;
}

const TABS: { id: ResourceTab; label: string }[] = [
  { id: "spaces", label: "Espacios" },
  { id: "teachers", label: "Docentes" },
];

export function ResourcesView({ tab, onTabChange }: ResourcesViewProps) {
  return (
    <section className="page-section">
      <div className="page-heading">
        <div>
          <p className="eyebrow">03 · Recursos</p>
          <h2>Recursos</h2>
          <p className="muted">Infraestructura física y personal académico.</p>
        </div>
      </div>

      <Subnav items={TABS} active={tab} onChange={onTabChange} label="Recursos institucionales" />

      <div className="panel view-panel">
        {tab === "spaces" ? <SpacesPage /> : null}
        {tab === "teachers" ? <TeachersPage /> : null}
      </div>
    </section>
  );
}
