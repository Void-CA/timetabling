import { AreasPage } from "../pages/academic/AreasPage";
import { CohortsPage } from "../pages/academic/CohortsPage";
import { GroupsPage } from "../pages/academic/GroupsPage";
import { SectionsPage } from "../pages/academic/SectionsPage";
import { SubjectsPage } from "../pages/academic/SubjectsPage";
import type { AcademicTab } from "../routes";
import { Subnav } from "../shared/Subnav";

interface AcademicViewProps {
  tab: AcademicTab;
  onTabChange: (tab: AcademicTab) => void;
}

const TABS: { id: AcademicTab; label: string }[] = [
  { id: "areas", label: "Áreas" },
  { id: "subjects", label: "Materias" },
  { id: "cohorts", label: "Cohortes" },
  { id: "groups", label: "Grupos" },
  { id: "sections", label: "Secciones" },
];

export function AcademicView({ tab, onTabChange }: AcademicViewProps) {
  return (
    <section className="page-section">
      <div className="page-heading">
        <div>
          <p className="eyebrow">02 · Capa académica</p>
          <h2>Académico</h2>
          <p className="muted">Catálogo, cohortes, grupos y oferta por sección.</p>
        </div>
      </div>

      <Subnav items={TABS} active={tab} onChange={onTabChange} label="Catálogo académico" />

      <div className="panel view-panel">
        {tab === "areas" ? <AreasPage /> : null}
        {tab === "subjects" ? <SubjectsPage /> : null}
        {tab === "cohorts" ? <CohortsPage /> : null}
        {tab === "groups" ? <GroupsPage /> : null}
        {tab === "sections" ? <SectionsPage /> : null}
      </div>
    </section>
  );
}
