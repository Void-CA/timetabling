import { useEffect, useMemo, useState } from "react";
import { Plus, Trash2 } from "lucide-react";
import { Button } from "../../../ui/Button";
import { ConfirmButton } from "../../../ui/ConfirmButton";
import { Field, inputClass, selectClass } from "../../../ui/Field";
import { NumberInput } from "../../../ui/NumberInput";
import { panelClass } from "../../../ui/Panel";
import { Subnav } from "../../../shared/Subnav";
import { cx } from "../../../ui/cx";
import { nextId } from "../../../workspace/format";
import type {
  CurriculumEntryDto,
  ProgramDto,
  SubjectDto,
} from "../../../workspace/types";
import { useWorkspace } from "../../../workspace/WorkspaceContext";
import {
  entriesForProgram,
  entryFor,
  makeArea,
  termTitle,
} from "../curriculum";
import { AddSubjectPanel } from "./AddSubjectPanel";
import { CurriculumDag } from "./CurriculumDag";
import { EntryEditor } from "./EntryEditor";
import { TermsBoard } from "./TermsBoard";

type CurriculumMode = "terms" | "dag";

const MODE_ITEMS: { id: CurriculumMode; label: string }[] = [
  { id: "terms", label: "Cuatrimestral" },
  { id: "dag", label: "DAG" },
];

const TERM_LABELS = ["Cuatrimestre", "Semestre"];

export function CurriculumView() {
  const { workspace, updateInstitution } = useWorkspace();
  const [selectedProgramId, setSelectedProgramId] = useState<string | null>(null);
  const [mode, setMode] = useState<CurriculumMode>("terms");
  const [selectedSubjectId, setSelectedSubjectId] = useState<string | null>(null);
  const [addingLevel, setAddingLevel] = useState<number | null>(null);

  const institution = workspace?.parameters.institution;
  const programs = institution?.programs ?? [];

  useEffect(() => {
    if (!institution) return;
    if (programs.length === 0) {
      if (selectedProgramId !== null) setSelectedProgramId(null);
      return;
    }
    if (!selectedProgramId || !programs.some((program) => program.id === selectedProgramId)) {
      setSelectedProgramId(programs[0].id);
      setSelectedSubjectId(null);
      setAddingLevel(null);
    }
  }, [institution, programs, selectedProgramId]);

  useEffect(() => {
    if (!institution || !selectedProgramId || !selectedSubjectId) return;
    const stillExists = institution.curriculum.some(
      (entry) => entry.programId === selectedProgramId && entry.subjectId === selectedSubjectId,
    );
    if (!stillExists) setSelectedSubjectId(null);
  }, [institution, selectedProgramId, selectedSubjectId]);

  const program = programs.find((item) => item.id === selectedProgramId) ?? null;
  const entries = useMemo(
    () => (institution && program ? entriesForProgram(institution, program.id) : []),
    [institution, program],
  );
  const selectedEntry =
    institution && program && selectedSubjectId
      ? entryFor(institution, program.id, selectedSubjectId)
      : null;
  const maxUsedLevel = entries.reduce((max, entry) => Math.max(max, entry.level), 0);

  if (!workspace || !institution) return null;

  const patchProgram = (patch: Partial<ProgramDto>) => {
    if (!program) return;
    updateInstitution({
      ...institution,
      programs: institution.programs.map((item) =>
        item.id === program.id ? { ...item, ...patch } : item,
      ),
    });
  };

  const createProgram = () => {
    const id = nextId(institution.programs, "carrera");
    const created: ProgramDto = {
      id,
      name: "Nueva carrera",
      planName: "Plan vigente",
      termLabel: "Cuatrimestre",
      termCount: 10,
    };
    updateInstitution({ ...institution, programs: [...institution.programs, created] });
    setSelectedProgramId(id);
    setSelectedSubjectId(null);
    setAddingLevel(null);
  };

  const removeProgram = () => {
    if (!program) return;
    updateInstitution({
      ...institution,
      programs: institution.programs.filter((item) => item.id !== program.id),
      curriculum: institution.curriculum.filter((entry) => entry.programId !== program.id),
    });
    setSelectedProgramId(null);
    setSelectedSubjectId(null);
    setAddingLevel(null);
  };

  const selectProgram = (programId: string) => {
    setSelectedProgramId(programId);
    setSelectedSubjectId(null);
    setAddingLevel(null);
  };

  const patchEntry = (
    subjectId: string,
    patch: Partial<Pick<CurriculumEntryDto, "level" | "prerequisites">>,
  ) => {
    if (!program) return;
    updateInstitution({
      ...institution,
      curriculum: institution.curriculum.map((entry) =>
        entry.programId === program.id && entry.subjectId === subjectId
          ? { ...entry, ...patch }
          : entry,
      ),
    });
  };

  const patchSubject = (subjectId: string, patch: Partial<SubjectDto>) => {
    updateInstitution({
      ...institution,
      subjects: institution.subjects.map((subject) =>
        subject.id === subjectId ? { ...subject, ...patch } : subject,
      ),
    });
  };

  const removeEntry = (subjectId: string) => {
    if (!program) return;
    updateInstitution({
      ...institution,
      curriculum: institution.curriculum
        .filter((entry) => !(entry.programId === program.id && entry.subjectId === subjectId))
        .map((entry) =>
          entry.programId === program.id
            ? {
                ...entry,
                prerequisites: entry.prerequisites.filter((id) => id !== subjectId),
              }
            : entry,
        ),
    });
    setSelectedSubjectId(null);
  };

  const createAreaForSubject = (subjectId: string, name: string) => {
    const result = makeArea(institution.areas, name);
    if (result.error || !result.area) {
      return { error: result.error ?? "No se pudo crear el área." };
    }
    const area = result.area;
    updateInstitution({
      ...institution,
      areas: [...institution.areas, area],
      subjects: institution.subjects.map((subject) =>
        subject.id === subjectId ? { ...subject, areaId: area.id } : subject,
      ),
    });
    return { error: null, areaId: area.id };
  };

  const createAreaOnly = (name: string) => {
    const result = makeArea(institution.areas, name);
    if (result.error || !result.area) {
      return { error: result.error ?? "No se pudo crear el área." };
    }
    const area = result.area;
    updateInstitution({ ...institution, areas: [...institution.areas, area] });
    return { error: null, areaId: area.id };
  };

  const addExistingSubject = (subjectId: string) => {
    if (!program || addingLevel === null) return;
    if (institution.curriculum.some((entry) => entry.programId === program.id && entry.subjectId === subjectId)) {
      return;
    }
    const entry: CurriculumEntryDto = {
      programId: program.id,
      subjectId,
      level: addingLevel,
      prerequisites: [],
    };
    updateInstitution({ ...institution, curriculum: [...institution.curriculum, entry] });
    setSelectedSubjectId(subjectId);
    setAddingLevel(null);
  };

  const createSubjectInPlan = (subject: SubjectDto) => {
    if (!program || addingLevel === null) return;
    if (institution.subjects.some((item) => item.id === subject.id)) return;
    const entry: CurriculumEntryDto = {
      programId: program.id,
      subjectId: subject.id,
      level: addingLevel,
      prerequisites: [],
    };
    updateInstitution({
      ...institution,
      subjects: [...institution.subjects, subject],
      curriculum: [...institution.curriculum, entry],
    });
    setSelectedSubjectId(subject.id);
    setAddingLevel(null);
  };

  const selectEntry = (subjectId: string) => {
    setAddingLevel(null);
    setSelectedSubjectId(subjectId);
  };

  const addAtLevel = (level: number) => {
    setSelectedSubjectId(null);
    setAddingLevel(level);
  };

  const termLabelOptions = TERM_LABELS.includes(program?.termLabel ?? "")
    ? TERM_LABELS
    : program
      ? [program.termLabel, ...TERM_LABELS]
      : TERM_LABELS;

  return (
    <div className="grid gap-4">
      <section className={cx(panelClass, "grid gap-4 p-4 sm:p-5")}>
        <div className="flex flex-wrap items-end justify-between gap-3">
          <div className="grid min-w-0 flex-1 gap-1">
            <span className="text-[10px] font-semibold uppercase tracking-[0.16em] text-brand-600">
              Malla curricular
            </span>
            <h2 className="text-lg font-semibold tracking-tight text-ink">
              Carreras y planes de estudio
            </h2>
            <p className="max-w-2xl text-xs leading-relaxed text-ink-muted">
              Ubicá las materias del catálogo por nivel, definí sus prerrequisitos y revisá el
              plan como cuatrimestres o como grafo. Las materias y áreas son compartidas entre
              carreras.
            </p>
          </div>
          <Button variant="primary" size="sm" onClick={createProgram}>
            <Plus className="size-3.5" aria-hidden="true" />
            Nueva carrera
          </Button>
        </div>

        {programs.length > 0 ? (
          <div className="grid gap-3 border-t border-line pt-4">
            <div className="grid gap-3 sm:grid-cols-[minmax(220px,1.4fr)_minmax(160px,1fr)]">
              <Field label="Carrera">
                <select
                  className={selectClass}
                  value={program?.id ?? ""}
                  onChange={(event) => selectProgram(event.target.value)}
                >
                  {programs.map((item) => (
                    <option key={item.id} value={item.id}>
                      {item.name || item.id}
                    </option>
                  ))}
                </select>
              </Field>
              {program ? (
                <Field label="Nombre de la carrera">
                  <input
                    className={inputClass}
                    value={program.name}
                    onChange={(event) => patchProgram({ name: event.target.value })}
                  />
                </Field>
              ) : null}
            </div>

            {program ? (
              <>
                <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
                  <Field label="Plan activo">
                    <input
                      className={inputClass}
                      value={program.planName}
                      onChange={(event) => patchProgram({ planName: event.target.value })}
                    />
                  </Field>
                  <Field label="Tipo de período">
                    <select
                      className={selectClass}
                      value={program.termLabel}
                      onChange={(event) => patchProgram({ termLabel: event.target.value })}
                    >
                      {termLabelOptions.map((label) => (
                        <option key={label} value={label}>
                          {label}
                        </option>
                      ))}
                    </select>
                  </Field>
                  <Field
                    label="Cantidad de niveles"
                    className="max-w-40"
                  >
                    <NumberInput
                      className={inputClass}
                      min={Math.max(1, maxUsedLevel)}
                      max={40}
                      value={program.termCount}
                      onValueChange={(termCount) => patchProgram({ termCount })}
                    />
                  </Field>
                  <div className="flex items-end justify-end">
                    <ConfirmButton
                      variant="danger"
                      size="sm"
                      onConfirm={removeProgram}
                      confirmTitle="Eliminar carrera"
                      confirmMessage={`Se eliminará la carrera «${program.name}» y su malla curricular. Las materias, áreas y demás carreras se conservan.`}
                      confirmLabel="Eliminar carrera"
                    >
                      <Trash2 className="size-3.5" aria-hidden="true" />
                      Eliminar carrera
                    </ConfirmButton>
                  </div>
                </div>
                {maxUsedLevel > 0 ? (
                  <p className="text-[11px] text-ink-faint">
                    Los niveles se muestran hasta «{termTitle(program.termLabel, maxUsedLevel)}»;
                    no podés reducir la cantidad por debajo del nivel máximo usado.
                  </p>
                ) : null}
              </>
            ) : null}
          </div>
        ) : null}
      </section>

      {!program ? (
        <section className={cx(panelClass, "grid gap-3 p-6 text-center")}>
          <p className="text-sm font-semibold text-ink">Todavía no hay carreras</p>
          <p className="mx-auto max-w-lg text-xs leading-relaxed text-ink-muted">
            Creá una carrera para empezar a armar su malla curricular por cuatrimestres. También
            podés cargar una malla completa desde la importación de datos.
          </p>
          <div className="flex justify-center">
            <Button variant="primary" size="md" onClick={createProgram}>
              <Plus className="size-4" aria-hidden="true" />
              Crear primera carrera
            </Button>
          </div>
        </section>
      ) : (
        <div className="grid items-start gap-4 xl:grid-cols-[minmax(0,1fr)_340px]">
          <section className="grid min-w-0 gap-3">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <Subnav
                items={MODE_ITEMS}
                active={mode}
                onChange={setMode}
                label="Vista de la malla"
              />
              <span className="text-[11px] text-ink-faint">
                {entries.length} materia{entries.length === 1 ? "" : "s"} · {program.planName}
              </span>
            </div>

            {mode === "terms" ? (
              <TermsBoard
                institution={institution}
                program={program}
                entries={entries}
                selectedSubjectId={selectedSubjectId}
                onSelect={selectEntry}
                onAdd={addAtLevel}
              />
            ) : (
              <CurriculumDag
                institution={institution}
                program={program}
                entries={entries}
                selectedSubjectId={selectedSubjectId}
                onSelect={selectEntry}
              />
            )}
          </section>

          <aside className="grid min-w-0 gap-3 xl:sticky xl:top-4">
            {selectedEntry ? (
              <EntryEditor
                key={`${program.id}:${selectedEntry.subjectId}`}
                institution={institution}
                program={program}
                entry={selectedEntry}
                entries={entries}
                onPatchSubject={patchSubject}
                onPatchEntry={patchEntry}
                onRemoveEntry={removeEntry}
                onCreateAreaForSubject={createAreaForSubject}
              />
            ) : addingLevel !== null ? (
              <AddSubjectPanel
                key={`${program.id}:${addingLevel}`}
                institution={institution}
                program={program}
                level={addingLevel}
                entries={entries}
                onCancel={() => setAddingLevel(null)}
                onAddExisting={addExistingSubject}
                onCreateSubject={createSubjectInPlan}
                onCreateArea={createAreaOnly}
              />
            ) : (
              <section className={cx(panelClass, "grid gap-3 p-4")}>
                <div className="grid gap-0.5">
                  <h3 className="text-sm font-semibold text-ink">Resumen del plan</h3>
                  <p className="text-[11px] leading-relaxed text-ink-muted">
                    Seleccioná una materia en la malla para editar sus datos, cambiar de nivel o
                    marcar prerrequisitos; usá + en una columna para agregar materias.
                  </p>
                </div>
                <dl className="grid grid-cols-2 gap-2 text-xs">
                  <div className="rounded-lg border border-line bg-surface-soft px-3 py-2">
                    <dt className="text-[10px] uppercase tracking-wide text-ink-faint">Materias</dt>
                    <dd className="text-base font-semibold text-ink">{entries.length}</dd>
                  </div>
                  <div className="rounded-lg border border-line bg-surface-soft px-3 py-2">
                    <dt className="text-[10px] uppercase tracking-wide text-ink-faint">
                      Sin prerrequisitos
                    </dt>
                    <dd className="text-base font-semibold text-ink">
                      {entries.filter((entry) => entry.prerequisites.length === 0).length}
                    </dd>
                  </div>
                  <div className="rounded-lg border border-line bg-surface-soft px-3 py-2">
                    <dt className="text-[10px] uppercase tracking-wide text-ink-faint">
                      Niveles usados
                    </dt>
                    <dd className="text-base font-semibold text-ink">{maxUsedLevel}</dd>
                  </div>
                  <div className="rounded-lg border border-line bg-surface-soft px-3 py-2">
                    <dt className="text-[10px] uppercase tracking-wide text-ink-faint">
                      Prerrequisitos
                    </dt>
                    <dd className="text-base font-semibold text-ink">
                      {entries.reduce((total, entry) => total + entry.prerequisites.length, 0)}
                    </dd>
                  </div>
                </dl>
              </section>
            )}
          </aside>
        </div>
      )}
    </div>
  );
}
