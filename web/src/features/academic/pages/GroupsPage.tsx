import { useState } from "react";
import { Trash2, WandSparkles } from "lucide-react";
import { groupLabel, nextId } from "../../../workspace/format";
import { generateGroups } from "../../../workspace/api";
import { GenerationPreview, PreviewNotice } from "../../../shared/GenerationPreview";
import { MasterDetail } from "../../../shared/MasterDetail";
import type { GenerationPreviewDto, StudentGroupDto } from "../../../workspace/types";
import { useWorkspace } from "../../../workspace/WorkspaceContext";
import { Button } from "../../../ui/Button";
import {
  Field,
  fieldGridClass,
  inputClass,
  selectClass,
} from "../../../ui/Field";

export function GroupsPage() {
  const { workspace, updateInstitution, replaceWorkspace } = useWorkspace();
  const [maxGroupSize, setMaxGroupSize] = useState(30);
  const [groupOverrides, setGroupOverrides] = useState<Record<string, string>>({});
  const [preview, setPreview] = useState<GenerationPreviewDto | null>(null);
  const [busy, setBusy] = useState(false);
  const [notice, setNotice] = useState<{ tone: "neutral" | "danger" | "success"; text: string } | null>(
    null,
  );

  if (!workspace) return null;
  const { institution } = workspace.parameters;
  const eligibleCohorts = institution.cohorts.filter((cohort) => (cohort.students ?? 0) > 0);

  const runGeneration = async (dryRun: boolean) => {
    setBusy(true);
    setNotice(null);
    try {
      const groupCounts: Record<string, number> = {};
      for (const cohort of eligibleCohorts) {
        const raw = groupOverrides[cohort.id]?.trim();
        if (!raw) continue;
        const value = Number(raw);
        if (!Number.isInteger(value) || value < 1) {
          throw new Error(`La cantidad de grupos de '${cohort.name}' debe ser un entero positivo.`);
        }
        groupCounts[cohort.id] = value;
      }
      const response = await generateGroups({
        expectedRevision: workspace.revision,
        maxGroupSize,
        groupCounts,
        dryRun,
      });
      setPreview(response.preview);
      if (!dryRun) {
        replaceWorkspace(response.workspace);
        setPreview(null);
        setNotice({
          tone: "success",
          text: `Se aplicaron ${response.preview.changes.length} cambio${response.preview.changes.length === 1 ? "" : "s"} en los grupos.`,
        });
      }
    } catch (cause) {
      setNotice({
        tone: "danger",
        text: cause instanceof Error ? cause.message : "No se pudieron generar los grupos.",
      });
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="grid gap-5">
      <section className="grid gap-3 rounded-xl border border-line bg-surface-soft p-4">
        <div className="flex flex-wrap items-start justify-between gap-3">
          <div className="grid gap-1">
            <h3 className="text-sm font-semibold tracking-tight text-ink">
              Generación automática de grupos
            </h3>
            <p className="text-xs leading-relaxed text-ink-muted">
              Cada cohorte con matrícula declarada se reparte en grupos balanceados según el
              tamaño máximo. Los IDs generados son estables ({`{cohorte}-g01`}…).
            </p>
          </div>
          <Button
            variant="primary"
            size="sm"
            disabled={busy || eligibleCohorts.length === 0}
            onClick={() => void runGeneration(true)}
          >
            <WandSparkles className="size-3.5" aria-hidden="true" />
            Previsualizar
          </Button>
        </div>

        {eligibleCohorts.length === 0 ? (
          <PreviewNotice>
            Ninguna cohorte tiene matrícula declarada. Cargá “Estudiantes” en Cohortes o importá
            la tabla de cohortes para generar grupos.
          </PreviewNotice>
        ) : (
          <>
            <div className="max-w-xs">
              <Field label="Tamaño máximo de grupo">
                <input
                  className={inputClass}
                  type="number"
                  min={1}
                  value={maxGroupSize}
                  onChange={(event) => {
                    setMaxGroupSize(Number(event.target.value));
                    setPreview(null);
                  }}
                />
              </Field>
            </div>
            <div className="grid gap-2 sm:grid-cols-2 xl:grid-cols-3">
              {eligibleCohorts.map((cohort) => (
                <label
                  className="flex items-center justify-between gap-3 rounded-lg border border-line bg-surface px-3 py-2 text-xs text-ink-muted"
                  key={cohort.id}
                >
                  <span className="min-w-0 truncate">
                    <strong className="block truncate text-[13px] text-ink">{cohort.name}</strong>
                    {cohort.students} estudiantes · grupos fijos (opcional)
                  </span>
                  <input
                    className="h-8 w-16 rounded-md border border-line bg-surface px-2 text-center text-xs tabular-nums"
                    type="number"
                    min={1}
                    placeholder="auto"
                    value={groupOverrides[cohort.id] ?? ""}
                    onChange={(event) => {
                      setGroupOverrides((previous) => ({
                        ...previous,
                        [cohort.id]: event.target.value,
                      }));
                      setPreview(null);
                    }}
                  />
                </label>
              ))}
            </div>
          </>
        )}

        {notice ? <PreviewNotice tone={notice.tone}>{notice.text}</PreviewNotice> : null}
        {preview ? <GenerationPreview preview={preview} /> : null}
        {preview && preview.changes.length > 0 ? (
          <div className="flex justify-end">
            <Button
              variant="primary"
              size="sm"
              disabled={busy}
              onClick={() => void runGeneration(false)}
            >
              Aplicar cambios
            </Button>
          </div>
        ) : null}
      </section>

      <MasterDetail<StudentGroupDto>
        items={institution.studentGroups}
        onChange={(studentGroups) => updateInstitution({ ...institution, studentGroups })}
        getId={(group) => group.id}
        getTitle={(group) => groupLabel(institution, group.id)}
        getMeta={(group) => `${group.size} estudiantes`}
        createItem={() => ({
          id: nextId(institution.studentGroups, "grupo"),
          cohortId: institution.cohorts[0]?.id ?? "",
          size: 30,
        })}
        addLabel="Grupo"
        renderDetail={(group, _index, update, remove) => (
          <div className="grid gap-4">
            <div className="flex flex-wrap items-start justify-between gap-3">
              <h3 className="text-base font-semibold tracking-tight text-ink">
                {groupLabel(institution, group.id)}
              </h3>
              <Button variant="danger" size="sm" onClick={remove}>
                <Trash2 className="size-3.5" aria-hidden="true" />
                Eliminar grupo
              </Button>
            </div>
            <div className={fieldGridClass}>
              <Field label="Cohorte">
                <select
                  className={selectClass}
                  value={group.cohortId}
                  onChange={(event) => update({ cohortId: event.target.value })}
                >
                  {institution.cohorts.map((cohort) => (
                    <option key={cohort.id} value={cohort.id}>
                      {cohort.name}
                    </option>
                  ))}
                </select>
              </Field>
              <Field label="Tamaño">
                <input
                  className={inputClass}
                  type="number"
                  min={1}
                  value={group.size}
                  onChange={(event) => update({ size: Number(event.target.value) })}
                />
              </Field>
            </div>
            <p className="text-xs leading-relaxed text-ink-faint">
              Unidad atómica de estudiantes para matrícula y solapes.
            </p>
          </div>
        )}
      />
    </div>
  );
}
