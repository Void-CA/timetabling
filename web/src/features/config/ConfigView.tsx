import { cx } from "../../ui/cx";
import { PageHeading } from "../../ui/PageHeading";
import { panelClass } from "../../ui/Panel";
import { AcademicPage } from "../academic/AcademicPage";
import { CalendarView } from "../calendar/CalendarView";
import { TeachersPage } from "../resources/pages/TeachersPage";
import { SpacesView } from "../spaces/SpacesView";
import { Subnav } from "../../shared/Subnav";
import { ConfigTools } from "./ConfigTools";
import { CONFIG_TABS, type ConfigTab } from "./tabs";

interface ConfigViewProps {
  tab: ConfigTab;
  onTabChange: (tab: ConfigTab) => void;
}

export function ConfigView({ tab, onTabChange }: ConfigViewProps) {
  return (
    <section className="grid gap-5">
      <PageHeading
        eyebrow="Configuración"
        title="Configuración"
        description="Datos de configuración institucional: malla curricular y catálogo académico, docentes, espacios y calendario."
      />

      <Subnav items={CONFIG_TABS} active={tab} onChange={onTabChange} label="Configuración" />

      {tab === "academic" ? (
        <AcademicPage />
      ) : tab === "spaces" ? (
        <SpacesView />
      ) : tab === "calendar" ? (
        <CalendarView />
      ) : (
        <div className={cx(panelClass, "min-w-0 p-5 sm:p-6")}>
          {tab === "teachers" ? <TeachersPage /> : null}
        </div>
      )}

      <ConfigTools />
    </section>
  );
}
