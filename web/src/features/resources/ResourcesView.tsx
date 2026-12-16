import { cx } from "../../ui/cx";
import { PageHeading } from "../../ui/PageHeading";
import { panelClass } from "../../ui/Panel";
import { SpacesPage } from "./pages/SpacesPage";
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
        eyebrow="03 · Recursos"
        title="Recursos"
        description="Infraestructura física y personal académico."
      />

      <Subnav
        items={RESOURCE_TABS}
        active={tab}
        onChange={onTabChange}
        label="Recursos institucionales"
      />

      <div className={cx(panelClass, "min-w-0 p-5 sm:p-6")}>
        {tab === "spaces" ? <SpacesPage /> : null}
        {tab === "teachers" ? <TeachersPage /> : null}
      </div>
    </section>
  );
}
