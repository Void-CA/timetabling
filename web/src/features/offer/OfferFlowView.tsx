import { useEffect, useRef, useState } from "react";
import { Check } from "lucide-react";
import { PageHeading } from "../../ui/PageHeading";
import { cx } from "../../ui/cx";
import { useWorkspace } from "../../workspace/WorkspaceContext";
import { DemandStep } from "./steps/DemandStep";
import { ExportStep } from "./steps/ExportStep";
import { GroupsStep } from "./steps/GroupsStep";
import { ResourcesStep } from "./steps/ResourcesStep";
import { ScheduleStep } from "./steps/ScheduleStep";
import type { OfferStep } from "./steps";

interface OfferFlowViewProps {
  step?: OfferStep;
  onStepChange: (step: OfferStep) => void;
}

export function OfferFlowView({ step, onStepChange }: OfferFlowViewProps) {
  const { workspace } = useWorkspace();

  if (!workspace) return null;
  const { institution } = workspace.parameters;
  const { validation, evaluation } = workspace.results;

  const scheduled = evaluation.demand.scheduledSessions;
  const required = evaluation.demand.requiredSessions;
  const demandDone = institution.demands.length > 0 && institution.subjects.length > 0;
  const resourcesDone = institution.teachers.length > 0 && institution.spaces.length > 0;
  const groupsDone = institution.groups.length > 0;
  const scheduleDone = validation.valid && required > 0;
  const exportDone = scheduleDone;

  const steps: {
    id: OfferStep;
    label: string;
    detail: string;
    done: boolean;
  }[] = [
    {
      id: "demand",
      label: "Materias y demanda",
      detail: `${institution.demands.length} demandas · ${institution.subjects.length} materias`,
      done: demandDone,
    },
    {
      id: "resources",
      label: "Docentes y espacios",
      detail: `${institution.teachers.length} docentes · ${institution.spaces.length} espacios`,
      done: resourcesDone,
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
      <PageHeading
        eyebrow="Oferta"
        title="Oferta del período"
        description="Cargá la demanda, generá los grupos, armá el horario y exportá la oferta para inscripción."
      />

      <nav aria-label="Pasos de la oferta" className="grid gap-2 overflow-x-auto pb-1 sm:grid-cols-5">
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

      {active === "demand" ? <DemandStep onNext={() => goNext("resources")} /> : null}
      {active === "resources" ? (
        <ResourcesStep
          onNext={() => goNext("groups")}
          onBack={() => goNext("demand")}
        />
      ) : null}
      {active === "groups" ? (
        <GroupsStep onNext={() => goNext("schedule")} onBack={() => goNext("resources")} />
      ) : null}
      {active === "schedule" ? (
        <ScheduleStep onNext={() => goNext("export")} onBack={() => goNext("groups")} />
      ) : null}
      {active === "export" ? <ExportStep onBack={() => goNext("schedule")} /> : null}
    </section>
  );
}
