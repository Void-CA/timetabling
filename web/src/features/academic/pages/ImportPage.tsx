import { useState, type ChangeEvent } from "react";
import { Download, FileUp, TableProperties } from "lucide-react";
import { importTable } from "../../../workspace/api";
import { ChangeList, PreviewNotice } from "../../../shared/GenerationPreview";
import type { ImportResponse } from "../../../workspace/types";
import { useWorkspace } from "../../../workspace/WorkspaceContext";
import { Button } from "../../../ui/Button";
import { navigate } from "../../../app/routes";
import { Field, inputClass, selectClass } from "../../../ui/Field";

interface ImportTargetSpec {
  id: string;
  label: string;
  description: string;
  sample: string;
}

const TARGETS: ImportTargetSpec[] = [
  {
    id: "areas",
    label: "Áreas",
    description: "Catálogo de áreas de conocimiento (columnas: id, name).",
    sample: "id,name\nmat,Matemática\ncomp,Computación",
  },
  {
    id: "subjects",
    label: "Materias",
    description:
      "Catálogo de materias con carga semanal y tipo de espacio requerido (id, name, area_id, weekly_periods, required_kind).",
    sample:
      "id,name,area_id,weekly_periods,required_kind\nmate-1,Matemática I,mat,4,aula\nprog-1,Programación I,comp,3,salon-computo",
  },
  {
    id: "programs",
    label: "Carreras",
    description:
      "Carreras con su plan activo (id, name, plan_name). Al importar una malla se crean automáticamente.",
    sample:
      "id,name,plan_name\nime,Ingeniería Electromecánica,2026",
  },
  {
    id: "curriculum",
    label: "Malla curricular",
    description:
      "Ubicación de materias por año y cuatrimestre y prerrequisitos (program_id, subject_id, year, term, prerequisites). Años 1–4: cuatrimestres 1–3; año 5: solo cuatrimestre 1. Los prerrequisitos se separan con | o ; y no puede haber ciclos.",
    sample:
      "program_id,subject_id,year,term,prerequisites\nime,mate-1,1,1,\nime,mate-2,1,2,mate-1",
  },
  {
    id: "teachers",
    label: "Docentes",
    description:
      "Docentes: áreas habilitadas separadas por | y tope semanal opcional (id, name, areas, max_weekly_periods). La disponibilidad se conserva si ya existe.",
    sample:
      "id,name,areas,max_weekly_periods\nt-mate,Ana Pérez,mat|comp,20\nt-dibujo,Luis Gómez,dis,",
  },
  {
    id: "spaces",
    label: "Espacios",
    description:
      "Aulas y espacios: capacidad y tipo (id, name, capacity, kind). La disponibilidad se conserva si el espacio ya existe.",
    sample:
      "id,name,capacity,kind\na101,A101,40,aula\nlab,Lab de cómputo,35,salon-computo",
  },
  {
    id: "demands",
    label: "Demanda",
    description:
      "Estudiantes esperados por materia, año y turno (subject_id, year, shift, students). Después generá la oferta de grupos.",
    sample:
      "subject_id,year,shift,students\nmate-1,1,Diurno,58\nmate-1,1,Sabatino,24",
  },
  {
    id: "availability",
    label: "Disponibilidad",
    description:
      "Disponibilidad de docentes y espacios por día y horario (resource_type, code, windows). Reemplaza la del recurso; vacío = sin restricción.",
    sample:
      "resource_type,code,windows\nteacher,t-comp,Lunes 09:00-12:00; Martes 14:00-16:40\nspace,a101,",
  },
  {
    id: "enrollments",
    label: "Inscripción real",
    description:
      "Inscriptos reales por grupo para revisar sobrecupo o subocupación (group_id, enrolled_students).",
    sample: "group_id,enrolled_students\nmate-1-A1-G1,29\nprog-1-A1-G1,24",
  },
];

export function ImportPage() {
  const { workspace, replaceWorkspace } = useWorkspace();
  const [targetId, setTargetId] = useState(TARGETS[0].id);
  const [content, setContent] = useState("");
  const [sourceReference, setSourceReference] = useState("");
  const [result, setResult] = useState<ImportResponse | null>(null);
  const [busy, setBusy] = useState(false);
  const [notice, setNotice] = useState<{ tone: "neutral" | "danger" | "success"; text: string } | null>(
    null,
  );

  if (!workspace) return null;
  const target = TARGETS.find((item) => item.id === targetId) ?? TARGETS[0];

  const changeTarget = (id: string) => {
    setTargetId(id);
    setResult(null);
    setNotice(null);
  };

  const loadTemplate = () => {
    setContent(target.sample);
    setResult(null);
    setNotice(null);
  };

  const downloadTemplate = () => {
    const blob = new Blob([`${target.sample}\n`], { type: "text/csv;charset=utf-8" });
    const url = URL.createObjectURL(blob);
    const anchor = document.createElement("a");
    anchor.href = url;
    anchor.download = `${target.id}-plantilla.csv`;
    anchor.click();
    URL.revokeObjectURL(url);
  };

  const loadFile = async (event: ChangeEvent<HTMLInputElement>) => {
    const file = event.target.files?.[0];
    if (!file) return;
    setContent(await file.text());
    setResult(null);
    setNotice(null);
    event.target.value = "";
  };

  const runImport = async (dryRun: boolean) => {
    setBusy(true);
    setNotice(null);
    try {
      const response = await importTable({
        expectedRevision: workspace.revision,
        target: target.id,
        format: "auto",
        content,
        dryRun,
        sourceReference: sourceReference.trim() || null,
      });
      setResult(response);
      if (!dryRun) {
        if (response.applied) {
          replaceWorkspace(response.workspace);
          setNotice({
            tone: "success",
            text: `Importación aplicada: ${response.changes.length} cambio${response.changes.length === 1 ? "" : "s"}.`,
          });
        } else {
          setNotice({
            tone: "danger",
            text: "La importación no se aplicó porque la tabla tiene errores.",
          });
        }
      }
    } catch (cause) {
      setNotice({
        tone: "danger",
        text: cause instanceof Error ? cause.message : "No se pudo importar la tabla.",
      });
    } finally {
      setBusy(false);
    }
  };

  const canApply =
    result !== null &&
    result.errors.length === 0 &&
    result.changes.length > 0 &&
    !result.applied;

  return (
    <div className="grid gap-5">
      <section className="grid gap-3 rounded-xl border border-line bg-surface-soft p-4">
        <div className="grid gap-1">
          <h3 className="text-sm font-semibold tracking-tight text-ink">
            Importación masiva CSV / TSV
          </h3>
          <p className="text-xs leading-relaxed text-ink-muted">
            Cargá o pegá una tabla (por ejemplo desde una hoja de cálculo) con encabezados en la
            primera fila. Se valida y previsualiza antes de aplicar; las filas se insertan o
            actualizan por su clave sin borrar elementos ausentes.
          </p>
        </div>

        <div className="grid gap-3 md:grid-cols-[minmax(200px,280px)_minmax(0,1fr)]">
          <Field label="Tabla / entidad">
            <select
              className={selectClass}
              value={targetId}
              onChange={(event) => changeTarget(event.target.value)}
            >
              {TARGETS.map((item) => (
                <option key={item.id} value={item.id}>
                  {item.label}
                </option>
              ))}
            </select>
          </Field>
          <Field label="Referencia de origen (opcional)">
            <input
              className={inputClass}
              placeholder="ej. planilla de secretaría académica 2027"
              value={sourceReference}
              onChange={(event) => setSourceReference(event.target.value)}
            />
          </Field>
        </div>

        <p className="text-xs leading-relaxed text-ink-muted">{target.description}</p>
        <p className="rounded-lg border border-line bg-surface px-3 py-2 text-[11px] leading-relaxed text-ink-faint">
          Orden sugerido de carga: Áreas → Materias → Carreras → Malla curricular → Docentes →
          Espacios → Demanda. Las filas se insertan o actualizan por clave; no se borran elementos
          ausentes.
        </p>

        <div className="flex flex-wrap items-center gap-2">
          <Button variant="soft" size="sm" onClick={loadTemplate}>
            <TableProperties className="size-3.5" aria-hidden="true" />
            Usar plantilla
          </Button>
          <Button variant="outline" size="sm" onClick={downloadTemplate}>
            <Download className="size-3.5" aria-hidden="true" />
            Descargar CSV
          </Button>
          <label className="inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-lg border border-line bg-surface px-3 text-xs font-semibold text-ink-muted transition-colors hover:border-brand-600 hover:text-brand-800">
            <FileUp className="size-3.5" aria-hidden="true" />
            Cargar archivo
            <input
              className="hidden"
              type="file"
              accept=".csv,.tsv,.txt,text/csv,text/tab-separated-values"
              onChange={(event) => void loadFile(event)}
            />
          </label>
        </div>

        <Field label="Contenido (CSV con comas o TSV pegado con tabulaciones)">
          <textarea
            className="min-h-48 w-full resize-y rounded-lg border border-line bg-surface px-3 py-2 font-mono text-xs leading-relaxed text-ink focus:border-brand-600 focus:outline-none focus:ring-2 focus:ring-brand-600/15"
            spellCheck={false}
            value={content}
            onChange={(event) => {
              setContent(event.target.value);
              setResult(null);
            }}
          />
        </Field>

        <div className="flex flex-wrap items-center justify-between gap-2">
          <span className="text-[11px] text-ink-faint">
            {content.trim() ? `${content.split(/\r?\n/).filter(Boolean).length} línea(s)` : "Sin contenido"}
          </span>
          <div className="flex flex-wrap gap-2">
            <Button
              variant="primary"
              size="sm"
              disabled={busy || !content.trim()}
              onClick={() => void runImport(true)}
            >
              Previsualizar
            </Button>
            <Button
              variant="primary"
              size="sm"
              disabled={busy || !canApply}
              onClick={() => void runImport(false)}
            >
              Aplicar importación
            </Button>
          </div>
        </div>

        {notice ? <PreviewNotice tone={notice.tone}>{notice.text}</PreviewNotice> : null}
        {notice?.tone === "success" ? (
          <div className="flex justify-end">
            <Button
              variant="soft"
              size="sm"
              onClick={() => navigate({ page: "offer", step: "groups" })}
            >
              Ir a Grupos para generar la oferta
            </Button>
          </div>
        ) : null}
      </section>

      {result ? (
        <section className="grid gap-3">
          {result.errors.length > 0 ? (
            <ul className="grid max-h-72 gap-1 overflow-y-auto rounded-xl border border-danger-line bg-danger-bg px-3 py-2 text-xs text-danger">
              {result.errors.map((issue, index) => (
                <li key={index}>
                  {issue.row !== null ? <strong>Fila {issue.row}: </strong> : null}
                  {issue.column ? <code className="mr-1">[{issue.column}]</code> : null}
                  {issue.message}
                </li>
              ))}
            </ul>
          ) : (
            <div className="grid gap-2 rounded-xl border border-line bg-surface p-3">
              <div className="flex flex-wrap items-center gap-2 text-xs text-ink-muted">
                <strong className="text-ink">Cambios propuestos</strong>
                <span>
                  {result.changes.length} cambio
                  {result.changes.length === 1 ? "" : "s"} · {target.label}
                </span>
                {result.applied ? <span className="text-brand-800">Aplicada</span> : null}
              </div>
              <ChangeList changes={result.changes} />
              {result.warnings.length > 0 ? (
                <ul className="grid gap-1 rounded-lg border border-warning-line bg-warning-bg px-3 py-2 text-xs text-warning">
                  {result.warnings.map((warning, index) => (
                    <li key={index}>{warning}</li>
                  ))}
                </ul>
              ) : null}
            </div>
          )}
        </section>
      ) : null}
    </div>
  );
}
