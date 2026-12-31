import { useEffect, useRef, useState } from "react";
import { AlertTriangle, Check } from "lucide-react";
import { navigate } from "../../app/routes";
import { PageHeading } from "../../ui/PageHeading";
import { Button } from "../../ui/Button";
import { Field, selectClass } from "../../ui/Field";
import { cx } from "../../ui/cx";
import { offerTermLabel } from "../../workspace/format";
import { useWorkspace } from "../../workspace/WorkspaceContext";
import { DemandStep } from "./steps/DemandStep";
import { ExportStep } from "./steps/ExportStep";
import { GroupsStep } from "./steps/GroupsStep";
import { ScheduleStep } from "./steps/ScheduleStep";
import { demandKey, demandRows } from "./demand";
import type { OfferStep } from "./steps";

interface OfferFlowViewProps {
  step?: OfferStep;
  onStepChange: (step: OfferStep) => void;
}

export function OfferFlowView({ step, onStepChange }: OfferFlowViewProps) {
  const { workspace, updateInstitution } = useWorkspace();

  if (!workspace) return null;
  const { institution } = workspace.parameters;
  const { validation, evaluation } = workspace.results;

  const activeRows = demandRows(institution);
  const activeKeys = new Set(activeRows.map((row) => demandKey(row.subjectId, row.year)));
  const activeDemandCount = institution.demands.filter((demand) =>
    activeKeys.has(demandKey(demand.subjectId, demand.year)),
  ).length;

  const scheduled = evaluation.demand.scheduledSessions;
  const required = evaluation.demand.requiredSessions;
  const demandDone = activeRows.length > 0 && activeDemandCount > 0;
  const groupsDone = institution.groups.length > 0;
  const scheduleDone = validation.valid && required > 0;
  const exportDone = scheduleDone;
  const missingTeachers = institution.teachers.length === 0;
  const missingSpaces = institution.spaces.length === 0;

  const steps: {
    id: OfferStep;
    label: string;
    detail: string;
    done: boolean;
  }[] = [
    {
      id: "demand",
      label: "Demanda",
      detail: `${offerTermLabel(institution.offerTerm)} · ${activeDemandCount} demanda${
        activeDemandCount === 1 ? "" : "s"
      }`,
      done: demandDone,
    },
    {
      id: "groups",
      label: "Grupos",
      detail: `${institution.groups.length} grupo${institution.groups.length === 1 ? "" : "s"}`,
      done: groupsDone,
    },
    {
      id: "schedule",
      label: "Horario",
      detail: `${scheduled}/${required} sesiones ubicadas`,
      done: scheduleDone,
    },
    {
      id: "export",
      label: "Exportar",
      detail: exportDone ? "Oferta lista" : "Pendiente de horario",
      done: exportDone,
    },
  ];

  const recommended = steps.find((item) => !item.done)?.id ?? "export";
  const [fallbackStep, setFallbackStep] = useState<OfferStep>(() => recommended);
  const previousStep = useRef(step);

  useEffect(() => {
    if (step === undefined && previousStep.current !== undefined) {
      setFallbackStep(recommended);
    }
    previousStep.current = step;
  });

  const active = step ?? fallbackStep;

  const goNext = (next: OfferStep) => onStepChange(next);

  return (
    <section className="grid gap-5">
      <div className="flex flex-wrap items-start justify-between gap-4">
        <PageHeading
          eyebrow="Oferta"
          title="Oferta del cuatrimestre"
          description="Elegí el cuatrimestre, cargá la demanda desde la malla, generá los grupos, armá el horario y exportá la oferta."
        />
        <div className="w-60 shrink-0">
          <Field label="Cuatrimestre de la oferta">
            <select
              className={selectClass}
              value={institution.offerTerm}
              onChange={(event) =>
                updateInstitution({
                  ...institution,
                  offerTerm: Number(event.target.value),
                })
              }
            >
              <option value={1}>1º cuatrimestre (incluye 5º año)</option>
              <option value={2}>2º cuatrimestre</option>
              <option value={3}>3º cuatrimestre</option>
            </select>
          </Field>
        </div>
      </div>

      {missingTeachers || missingSpaces ? (
        <section className="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-warning-line bg-warning-bg p-3">
          <div className="grid gap-0.5">
            <p className="flex items-center gap-1.5 text-xs font-semibold text-warning">
              <AlertTriangle className="size-3.5" aria-hidden="true" />
              Para completar el horario faltan datos de configuración
            </p>
            <p className="text-xs leading-relaxed text-ink-muted">
              {missingTeachers ? "No hay docentes cargados." : ""}
              {missingTeachers && missingSpaces ? " " : ""}
              {missingSpaces ? "No hay espacios cargados." : ""} Podés cargarlos ahora y volver a
              la oferta sin perder lo que ya ingresaste.
            </p>
          </div>
          <div className="flex flex-wrap gap-2">
            {missingTeachers ? (
              <Button
                variant="outline"
                size="sm"
                onClick={() => navigate({ page: "config", tab: "teachers" })}
              >
                Cargar docentes
              </Button>
            ) : null}
            {missingSpaces ? (
              <Button
                variant="outline"
                size="sm"
                onClick={() => navigate({ page: "config", tab: "spaces" })}
              >
                Cargar espacios
              </Button>
            ) : null}
          </div>
        </section>
      ) : null}

      <nav aria-label="Pasos de la oferta" className="grid gap-2 overflow-x-auto pb-1 sm:grid-cols-4">
        {steps.map((item, index) => {
          const isActive = item.id === active;
          return (
            <button
              key={item.id}
              type="button"
              onClick={() => onStepChange(item.id)}
              aria-current={isActive ? "step" : undefined}
              className={cx(
                "flex min-w-[150px] cursor-pointer items-start gap-2 rounded-xl border px-3 py-2.5 text-left transition-colors",
                isActive
                  ? "border-brand-600 bg-brand-50 shadow-sm"
                  : "border-line bg-surface hover:border-brand-600",
              )}
            >
              <span
                className={cx(
                  "mt-0.5 grid size-5 shrink-0 place-items-center rounded-full border text-[10px] font-bold",
                  item.done
                    ? "border-brand-700 bg-brand-700 text-white"
                    : isActive
                      ? "border-brand-600 text-brand-800"
                      : "border-line-strong text-ink-faint",
                )}
              >
                {item.done ? <Check className="size-3" aria-hidden="true" /> : index + 1}
              </span>
              <span className="grid min-w-0 gap-0.5">
                <span
                  className={cx(
                    "truncate text-xs font-semibold",
                    isActive ? "text-brand-900" : "text-ink",
                  )}
                >
                  {item.label}
                </span>
                <span className="truncate text-[11px] text-ink-faint">{item.detail}</span>
              </span>
            </button>
          );
        })}
      </nav>

      {active === "demand" ? <DemandStep onNext={() => goNext("groups")} /> : null}
      {active === "groups" ? (
        <GroupsStep onNext={() => goNext("schedule")} onBack={() => goNext("demand")} />
      ) : null}
      {active === "schedule" ? (
        <ScheduleStep onNext={() => goNext("export")} onBack={() => goNext("groups")} />
      ) : null}
      {active === "export" ? <ExportStep onBack={() => goNext("schedule")} /> : null}
    </section>
  );
}
