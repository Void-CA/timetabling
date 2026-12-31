import { cx } from "../../ui/cx";
import { PageHeading } from "../../ui/PageHeading";
import { panelClass } from "../../ui/Panel";
import { AcademicPage } from "../academic/AcademicPage";
import { CalendarView } from "../calendar/CalendarView";
import { TeachersPage } from "../resources/pages/TeachersPage";
import { SpacesView } from "../spaces/SpacesView";
import { DataView } from "../data/DataView";
import { Subnav } from "../../shared/Subnav";
import { CONFIG_TABS, type ConfigTab } from "./tabs";

interface ConfigViewProps {
  tab: ConfigTab;
  onTabChange: (tab: ConfigTab) => void;
}

export function ConfigView({ tab, onTabChange }: ConfigViewProps) {
  return (
    <section className="grid gap-5">
      <PageHeading
        eyebrow="07 · Configuración"
        title="Configuración"
        description="Catálogo académico, docentes, espacios, calendario e importación de datos de la oferta."
      />

      <Subnav items={CONFIG_TABS} active={tab} onChange={onTabChange} label="Configuración" />

      {tab === "academic" ? (
        <AcademicPage />
      ) : tab === "spaces" ? (
        <SpacesView />
      ) : tab === "calendar" ? (
        <CalendarView />
      ) : tab === "data" ? (
        <DataView embedded />
      ) : (
        <div className={cx(panelClass, "min-w-0 p-5 sm:p-6")}>
          {tab === "teachers" ? <TeachersPage /> : null}
        </div>
      )}
    </section>
  );
}
