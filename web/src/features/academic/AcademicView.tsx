import { cx } from "../../ui/cx";
import { PageHeading } from "../../ui/PageHeading";
import { panelClass } from "../../ui/Panel";
import { AreasPage } from "./pages/AreasPage";
import { CohortsPage } from "./pages/CohortsPage";
import { GroupsPage } from "./pages/GroupsPage";
import { ImportPage } from "./pages/ImportPage";
import { SectionsPage } from "./pages/SectionsPage";
import { StudyPlansPage } from "./pages/StudyPlansPage";
import { SubjectsPage } from "./pages/SubjectsPage";
import { ACADEMIC_TABS, type AcademicTab } from "./tabs";
import { Subnav } from "../../shared/Subnav";

interface AcademicViewProps {
  tab: AcademicTab;
  onTabChange: (tab: AcademicTab) => void;
}

export function AcademicView({ tab, onTabChange }: AcademicViewProps) {
  return (
    <section className="grid gap-5">
      <PageHeading
        eyebrow="02 · Capa académica"
        title="Académico"
        description="Catálogo, planes de estudio, cohortes, grupos y oferta por sección."
      />

      <Subnav
        items={ACADEMIC_TABS}
        active={tab}
        onChange={onTabChange}
        label="Catálogo académico"
      />

      <div className={cx(panelClass, "min-w-0 p-5 sm:p-6")}>
        {tab === "areas" ? <AreasPage /> : null}
        {tab === "subjects" ? <SubjectsPage /> : null}
        {tab === "plans" ? <StudyPlansPage /> : null}
        {tab === "cohorts" ? <CohortsPage /> : null}
        {tab === "groups" ? <GroupsPage /> : null}
        {tab === "sections" ? <SectionsPage /> : null}
        {tab === "import" ? <ImportPage /> : null}
      </div>
    </section>
  );
}
