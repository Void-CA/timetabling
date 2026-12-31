import { cx } from "../../ui/cx";
import { PageHeading } from "../../ui/PageHeading";
import { panelClass } from "../../ui/Panel";
import { AreasPage } from "./pages/AreasPage";
import { DemandPage } from "./pages/DemandPage";
import { ImportPage } from "./pages/ImportPage";
import { OfferPage } from "./pages/OfferPage";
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
        eyebrow="02 · Oferta"
        title="Oferta"
        description="Catálogo de materias, demanda esperada por turno y grupos ofertados para inscripción."
      />

      <Subnav
        items={ACADEMIC_TABS}
        active={tab}
        onChange={onTabChange}
        label="Oferta académica"
      />

      <div className={cx(panelClass, "min-w-0 p-5 sm:p-6")}>
        {tab === "areas" ? <AreasPage /> : null}
        {tab === "subjects" ? <SubjectsPage /> : null}
        {tab === "demand" ? <DemandPage /> : null}
        {tab === "offer" ? <OfferPage /> : null}
        {tab === "import" ? <ImportPage /> : null}
      </div>
    </section>
  );
}
