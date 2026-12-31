import { useState } from "react";
import { Plus, Trash2 } from "lucide-react";
import { MasterDetail } from "../../../shared/MasterDetail";
import { Button } from "../../../ui/Button";
import { ConfirmButton } from "../../../ui/ConfirmButton";
import { Field, fieldGridClass, inputClass, selectClass } from "../../../ui/Field";
import { NumberInput } from "../../../ui/NumberInput";
import { panelClass } from "../../../ui/Panel";
import { SectionHeading } from "../../../ui/SectionHeading";
import { cx } from "../../../ui/cx";
import { areaName, nextId } from "../../../workspace/format";
import { SPACE_KINDS } from "../../../workspace/spaceKinds";
import type { AreaDto, SubjectDto } from "../../../workspace/types";
import { useWorkspace } from "../../../workspace/WorkspaceContext";
import { addAreaForSubject, makeArea, termTitle } from "../curriculum";
import { AreaPicker } from "./AreaPicker";
import { DatasetImportCard } from "../../offer/components/DatasetImportCard";

export function CatalogView() {
  const { workspace, updateInstitution } = useWorkspace();
  const [showImport, setShowImport] = useState(false);
  if (!workspace) return null;
  const { institution } = workspace.parameters;

  const changeSubjects = (subjects: SubjectDto[]) => {
    const subjectIds = new Set(subjects.map((subject) => subject.id));
    const curriculum = institution.curriculum
      .filter((entry) => subjectIds.has(entry.subjectId))
      .map((entry) => ({
        ...entry,
        prerequisites: entry.prerequisites.filter((id) => subjectIds.has(id)),
      }));
    updateInstitution({ ...institution, subjects, curriculum });
  };

  const createAreaForSubject = (subjectId: string, name: string) => {
    const result = addAreaForSubject(institution, subjectId, name);
    if (result.error || !result.institution) {
      return { error: result.error ?? "No se pudo crear el área." };
    }
    updateInstitution(result.institution);
    return { error: null, areaId: result.areaId };
  };

  return (
    <div className="grid gap-4">
      <section className={cx(panelClass, "min-w-0 p-5 sm:p-6")}>
        <div className="mb-4 flex flex-wrap items-start justify-between gap-3">
          <div className="grid max-w-2xl gap-1">
            <span className="text-[10px] font-semibold uppercase tracking-[0.16em] text-brand-600">
              Catálogo académico
            </span>
            <h2 className="text-lg font-semibold tracking-tight text-ink">
              Materias y áreas
            </h2>
            <p className="text-xs leading-relaxed text-ink-muted">
              Las materias son un catálogo único compartido entre carreras. Cada una pertenece a un
              área que agrupa la oferta y habilita docentes. El año, cuatrimestre y prerrequisitos
              se definen en la malla curricular de cada carrera.
            </p>
          </div>
          <Button variant="outline" size="sm" onClick={() => setShowImport((value) => !value)}>
            {showImport ? "Ocultar importación" : "Importar materias"}
          </Button>
        </div>

        {showImport ? <DatasetImportCard datasetId="subjects" className="mb-4" /> : null}

        {institution.areas.length === 0 ? (
          <div className="grid gap-2 rounded-xl border border-dashed border-line bg-surface-soft p-6 text-center">
            <p className="text-sm font-semibold text-ink">Primero creá un área</p>
            <p className="mx-auto max-w-lg text-xs leading-relaxed text-ink-muted">
              Las materias necesitan un área de conocimiento. Podés agregarla abajo en «Áreas del
              catálogo» y después volver a esta lista.
            </p>
          </div>
        ) : (
          <MasterDetail<SubjectDto>
            items={institution.subjects}
            onChange={changeSubjects}
            getId={(subject) => subject.id}
            getTitle={(subject) => subject.name || "Materia sin nombre"}
            getMeta={(subject) => {
              const usages = institution.curriculum.filter(
                (entry) => entry.subjectId === subject.id,
              ).length;
              return `${areaName(institution, subject.areaId)} · ${subject.weeklyPeriods} períodos${
                usages > 0 ? ` · ${usages} plan${usages === 1 ? "" : "es"}` : ""
              }`;
            }}
            getSearchText={(subject) =>
              `${subject.id} ${subject.name} ${areaName(institution, subject.areaId)}`
            }
            createItem={() => ({
              id: nextId(institution.subjects, "materia"),
              name: "Nueva materia",
              areaId: institution.areas[0]?.id ?? "",
              weeklyPeriods: 4,
              requiredKind: "aula",
            })}
            addLabel="Materia"
            renderDetail={(subject, _index, update, remove) => {
              const entries = institution.curriculum.filter(
                (entry) => entry.subjectId === subject.id,
              );
              const demandCount = institution.demands.filter(
                (demand) => demand.subjectId === subject.id,
              ).length;
              const groupCount = institution.groups.filter(
                (group) => group.subjectId === subject.id,
              ).length;
              return (
                <div className="grid gap-4">
                  <div className="flex flex-wrap items-start justify-between gap-3">
                    <div className="grid gap-0.5">
                      <h3 className="text-base font-semibold tracking-tight text-ink">
                        {subject.name || "Materia sin nombre"}
                      </h3>
                      <span className="text-[11px] text-ink-faint">Código {subject.id}</span>
                    </div>
                    <ConfirmButton
                      variant="danger"
                      size="sm"
                      onConfirm={remove}
                      confirmTitle="Eliminar materia"
                      confirmMessage={`Se eliminará la materia "${subject.name}" del catálogo y de las mallas curriculares. Los grupos y demandas que la referencian quedarán inconsistentes hasta que se corrija.`}
                      confirmLabel="Eliminar materia"
                    >
                      <Trash2 className="size-3.5" aria-hidden="true" />
                      Eliminar materia
                    </ConfirmButton>
                  </div>

                  <div className={fieldGridClass}>
                    <Field label="Nombre">
                      <input
                        className={inputClass}
                        value={subject.name}
                        onChange={(event) => update({ name: event.target.value })}
                      />
                    </Field>
                    <Field label="Área principal">
                      <AreaPicker
                        areas={institution.areas}
                        value={subject.areaId}
                        onSelect={(areaId) => update({ areaId })}
                        onCreate={(name) => createAreaForSubject(subject.id, name)}
                      />
                    </Field>
                    <Field label="Períodos semanales">
                      <NumberInput
                        className={inputClass}
                        min={1}
                        value={subject.weeklyPeriods}
                        onValueChange={(weeklyPeriods) => update({ weeklyPeriods })}
                      />
                    </Field>
                    <Field label="Tipo de espacio requerido">
                      <select
                        className={selectClass}
                        value={subject.requiredKind}
                        onChange={(event) =>
                          update({
                            requiredKind: event.target.value as SubjectDto["requiredKind"],
                          })
                        }
                      >
                        {SPACE_KINDS.map((kind) => (
                          <option key={kind.value} value={kind.value}>
                            {kind.label}
                          </option>
                        ))}
                      </select>
                    </Field>
                  </div>

                  <p className="text-xs leading-relaxed text-ink-faint">
                    La habilitación docente se valida por esta área principal. La carga y el tipo
                    de espacio son los valores por defecto al generar grupos desde la demanda.
                  </p>

                  <div className="grid gap-2 border-t border-line pt-3">
                    <SectionHeading
                      title="Dónde se cursa"
                      meta={
                        entries.length === 0
                          ? "sin carreras"
                          : `${entries.length} carrera${entries.length === 1 ? "" : "s"}`
                      }
                      level="subsection"
                    />
                    {entries.length === 0 ? (
                      <p className="text-xs leading-relaxed text-ink-faint">
                        Esta materia todavía no está asignada a ninguna malla curricular.
                        {demandCount + groupCount > 0
                          ? ` Tiene ${demandCount} demanda${demandCount === 1 ? "" : "s"} y ${groupCount} grupo${groupCount === 1 ? "" : "s"} en la oferta.`
                          : ""}
                      </p>
                    ) : (
                      <ul className="grid gap-1 text-xs text-ink-muted">
                        {entries.map((entry) => {
                          const program = institution.programs.find(
                            (item) => item.id === entry.programId,
                          );
                          return (
                            <li
                              key={`${entry.programId}:${entry.subjectId}`}
                              className="flex items-center justify-between gap-2 rounded-lg border border-line bg-surface-soft px-2.5 py-1.5"
                            >
                              <span className="font-medium text-ink">
                                {program?.name ?? entry.programId}
                              </span>
                              <span className="text-[11px] text-ink-faint">
                                {termTitle(entry.year, entry.term)}
                                {entry.prerequisites.length > 0
                                  ? ` · ${entry.prerequisites.length} prerrequisito${entry.prerequisites.length === 1 ? "" : "s"}`
                                  : ""}
                              </span>
                            </li>
                          );
                        })}
                      </ul>
                    )}
                  </div>
                </div>
              );
            }}
          />
        )}
      </section>

      <AreasManager />
    </div>
  );
}

function AreasManager() {
  const { workspace, updateInstitution } = useWorkspace();
  const [draftName, setDraftName] = useState("");
  const [error, setError] = useState<string | null>(null);
  if (!workspace) return null;
  const { institution } = workspace.parameters;

  const addArea = () => {
    const result = makeArea(institution.areas, draftName);
    if (result.error || !result.area) {
      setError(result.error ?? "No se pudo crear el área.");
      return;
    }
    setError(null);
    setDraftName("");
    updateInstitution({
      ...institution,
      areas: [...institution.areas, result.area],
    });
  };

  const renameArea = (areaId: string, name: string) => {
    updateInstitution({
      ...institution,
      areas: institution.areas.map((area) => (area.id === areaId ? { ...area, name } : area)),
    });
  };

  const removeArea = (area: AreaDto) => {
    updateInstitution({
      ...institution,
      areas: institution.areas.filter((item) => item.id !== area.id),
    });
  };

  return (
    <section className={cx(panelClass, "grid gap-4 p-5 sm:p-6")}>
      <div className="grid gap-1">
        <h2 className="text-base font-semibold tracking-tight text-ink">Áreas del catálogo</h2>
        <p className="text-xs leading-relaxed text-ink-muted">
          Las áreas agrupan materias y habilitan docentes. También podés crear un área nueva
          directamente desde una materia.
        </p>
      </div>

      <div className="flex flex-wrap items-start gap-2">
        <input
          className={cx(inputClass, "max-w-xs flex-1")}
          placeholder="Nombre del área nueva"
          value={draftName}
          onChange={(event) => {
            setDraftName(event.target.value);
            setError(null);
          }}
          onKeyDown={(event) => {
            if (event.key === "Enter") {
              event.preventDefault();
              addArea();
            }
          }}
        />
        <Button variant="soft" size="md" onClick={addArea}>
          <Plus className="size-4" aria-hidden="true" />
          Agregar área
        </Button>
      </div>
      {error ? <p className="text-[11px] text-danger">{error}</p> : null}

      {institution.areas.length === 0 ? (
        <p className="text-xs text-ink-faint">Todavía no hay áreas cargadas.</p>
      ) : (
        <div className="grid gap-2 sm:grid-cols-2">
          {institution.areas.map((area) => {
            const subjectCount = institution.subjects.filter(
              (subject) => subject.areaId === area.id,
            ).length;
            const teacherCount = institution.teachers.filter((teacher) =>
              teacher.areas.includes(area.id),
            ).length;
            return (
              <div
                key={area.id}
                className="flex items-center gap-2 rounded-xl border border-line bg-surface-soft p-2.5"
              >
                <input
                  className={cx(inputClass, "h-8 min-w-0 flex-1 text-xs")}
                  aria-label={`Nombre del área ${area.id}`}
                  value={area.name}
                  onChange={(event) => renameArea(area.id, event.target.value)}
                />
                <span className="shrink-0 whitespace-nowrap text-[11px] text-ink-faint">
                  {subjectCount} materia{subjectCount === 1 ? "" : "s"} · {teacherCount} docente
                  {teacherCount === 1 ? "" : "s"}
                </span>
                <ConfirmButton
                  variant="ghostDanger"
                  size="iconSm"
                  onConfirm={() => removeArea(area)}
                  confirmTitle="Eliminar área"
                  confirmMessage={`Se eliminará el área "${area.name}". Las materias y docentes que la referencian quedarán con un área inexistente hasta que se corrija.`}
                  confirmLabel="Eliminar área"
                  aria-label={`Eliminar área ${area.name}`}
                >
                  <Trash2 className="size-3.5" aria-hidden="true" />
                </ConfirmButton>
              </div>
            );
          })}
        </div>
      )}
    </section>
  );
}
