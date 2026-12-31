import { cx } from "../../ui/cx";
import { PageHeading } from "../../ui/PageHeading";
import { panelClass } from "../../ui/Panel";
import { TeachersPage } from "./pages/TeachersPage";
import { RESOURCE_TABS, type ResourceTab } from "./tabs";
import { Subnav } from "../../shared/Subnav";

interface ResourcesViewProps {
  tab: ResourceTab;
  onTabChange: (tab: ResourceTab) => void;
}

export function ResourcesView({ tab, onTabChange }: ResourcesViewProps) {
  return (
    <section className="grid gap-5">
      <PageHeading
        eyebrow="04 · Recursos"
        title="Recursos"
        description="Personal académico, áreas habilitadas y disponibilidad docente."
      />

      <Subnav
        items={RESOURCE_TABS}
        active={tab}
        onChange={onTabChange}
        label="Recursos institucionales"
      />

      <div className={cx(panelClass, "min-w-0 p-5 sm:p-6")}>
        {tab === "teachers" ? <TeachersPage /> : null}
      </div>
    </section>
  );
}
