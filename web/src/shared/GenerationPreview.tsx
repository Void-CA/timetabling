import type { ReactNode } from "react";
import type { GenerationPreviewDto, ProjectedChangeDto } from "../workspace/types";
import { Badge, type BadgeTone } from "../ui/Badge";
import { cx } from "../ui/cx";

const ACTION_LABEL: Record<string, string> = {
  create: "Crear",
  update: "Actualizar",
  remove: "Eliminar",
};

const ACTION_TONE: Record<string, BadgeTone> = {
  create: "success",
  update: "brand",
  remove: "danger",
};

const ENTITY_LABEL: Record<string, string> = {
  student_group: "Grupo",
  section: "Sección",
  area: "Área",
  subject: "Materia",
  space: "Espacio",
  teacher: "Docente",
  program: "Programa",
  study_plan: "Plan de estudios",
  curriculum_entry: "Entrada curricular",
  cohort: "Cohorte",
};

export function entityLabel(entity: string): string {
  return ENTITY_LABEL[entity] ?? entity;
}

export function actionLabel(action: string): string {
  return ACTION_LABEL[action] ?? action;
}

export function ChangeList({ changes }: { changes: ProjectedChangeDto[] }) {
  if (changes.length === 0) {
    return <p className="text-xs text-ink-faint">Sin cambios proyectados.</p>;
  }

  return (
    <div className="grid max-h-80 gap-1.5 overflow-y-auto pr-1">
      {changes.map((change, index) => (
        <div
          className="flex flex-wrap items-start gap-2 rounded-lg border border-line bg-surface px-3 py-2 text-xs"
          key={`${change.entity}:${change.id}:${index}`}
        >
          <Badge tone={ACTION_TONE[change.action] ?? "neutral"}>
            {actionLabel(change.action)}
          </Badge>
          <span className="font-semibold text-ink">{entityLabel(change.entity)}</span>
          <code className="rounded bg-surface-soft px-1.5 py-0.5 text-[11px] text-ink-muted">
            {change.id}
          </code>
          <span className="basis-full text-ink-muted sm:basis-auto">{change.detail}</span>
        </div>
      ))}
    </div>
  );
}

export function GenerationPreview({ preview }: { preview: GenerationPreviewDto }) {
  return (
    <div className="grid gap-2.5 rounded-xl border border-line bg-surface-soft p-3">
      <div className="flex flex-wrap items-center gap-2 text-xs text-ink-muted">
        <strong className="text-ink">Previsualización</strong>
        <span>
          {preview.changes.length} cambio{preview.changes.length === 1 ? "" : "s"} proyectado
          {preview.changes.length === 1 ? "" : "s"}
        </span>
      </div>
      <ChangeList changes={preview.changes} />
      {preview.warnings.length > 0 ? (
        <ul className="grid gap-1 rounded-lg border border-warning-line bg-warning-bg px-3 py-2 text-xs text-warning">
          {preview.warnings.map((warning, index) => (
            <li key={index}>{warning}</li>
          ))}
        </ul>
      ) : null}
    </div>
  );
}

export function PreviewNotice({
  tone = "neutral",
  children,
  className,
}: {
  tone?: "neutral" | "danger" | "success";
  children: ReactNode;
  className?: string;
}) {
  return (
    <p
      className={cx(
        "rounded-lg border px-3 py-2 text-xs leading-relaxed",
        tone === "danger" && "border-danger-line bg-danger-bg text-danger",
        tone === "success" && "border-success-line bg-success-bg text-brand-800",
        tone === "neutral" && "border-line bg-surface-soft text-ink-muted",
        className,
      )}
    >
      {children}
    </p>
  );
}
