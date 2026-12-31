import { useState } from "react";
import { Subnav } from "../../shared/Subnav";
import { CatalogView } from "./components/CatalogView";
import { CurriculumView } from "./components/CurriculumView";

type AcademicView = "curriculum" | "catalog";

const ACADEMIC_VIEWS: { id: AcademicView; label: string }[] = [
  { id: "curriculum", label: "Malla curricular" },
  { id: "catalog", label: "Catálogo de materias y áreas" },
];

export function AcademicPage() {
  const [view, setView] = useState<AcademicView>("curriculum");

  return (
    <div className="grid gap-4">
      <Subnav
        items={ACADEMIC_VIEWS}
        active={view}
        onChange={setView}
        label="Académico"
      />
      {view === "curriculum" ? <CurriculumView /> : <CatalogView />}
    </div>
  );
}
