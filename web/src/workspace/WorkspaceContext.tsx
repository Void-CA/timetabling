import {
  createContext,
  useContext,
  useEffect,
  useRef,
  useState,
  type ReactNode,
} from "react";
import { fetchWorkspace, resetWorkspace, saveWorkspace } from "./api";
import type {
  CalendarDto,
  InstitutionDto,
  WeeklyPlanDto,
  WorkspaceResponse,
} from "./types";

interface WorkspaceContextValue {
  workspace: WorkspaceResponse | null;
  loading: boolean;
  syncing: boolean;
  resetting: boolean;
  lastSavedAt: Date | null;
  error: string | null;
  setName: (name: string) => void;
  updateInstitution: (institution: InstitutionDto) => void;
  updateCalendar: (calendar: CalendarDto) => void;
  updatePlan: (plan: WeeklyPlanDto) => void;
  replaceWorkspace: (response: WorkspaceResponse) => void;
  reset: () => void;
}

const WorkspaceContext = createContext<WorkspaceContextValue | null>(null);

function paramsKey(name: string, institution: InstitutionDto, plan: WeeklyPlanDto): string {
  return JSON.stringify({ name, institution, plan });
}

export function WorkspaceProvider({ children }: { children: ReactNode }) {
  const [workspace, setWorkspace] = useState<WorkspaceResponse | null>(null);
  const [loading, setLoading] = useState(true);
  const [syncing, setSyncing] = useState(false);
  const [resetting, setResetting] = useState(false);
  const [lastSavedAt, setLastSavedAt] = useState<Date | null>(null);
  const [error, setError] = useState<string | null>(null);
  const lastSynced = useRef("");

  useEffect(() => {
    const controller = new AbortController();
    setLoading(true);

    fetchWorkspace(controller.signal)
      .then((response) => {
        lastSynced.current = paramsKey(
          response.name,
          response.parameters.institution,
          response.parameters.plan,
        );
        setWorkspace(response);
        setError(null);
        setLoading(false);
      })
      .catch((cause: unknown) => {
        if (!controller.signal.aborted) {
          setError(cause instanceof Error ? cause.message : "Error cargando el workspace");
          setLoading(false);
        }
      });

    return () => controller.abort();
  }, []);

  useEffect(() => {
    if (!workspace) return;
    const { institution, plan } = workspace.parameters;
    const key = paramsKey(workspace.name, institution, plan);
    if (key === lastSynced.current) return;

    const controller = new AbortController();
    const timer = window.setTimeout(() => {
      setSyncing(true);
      saveWorkspace(
        {
          name: workspace.name,
          expectedRevision: workspace.revision,
          parameters: { institution, plan },
        },
        controller.signal,
      )
        .then((response) => {
          if (controller.signal.aborted) return;
          lastSynced.current = key;
          setSyncing(false);
          setError(null);
          setLastSavedAt(new Date());
          setWorkspace((previous) =>
            previous
              ? {
                  ...previous,
                  storage: response.storage,
                  revision: response.revision,
                  provenance: response.provenance,
                  results: response.results,
                }
              : response,
          );
        })
        .catch((cause: unknown) => {
          if (!controller.signal.aborted) {
            setSyncing(false);
            setError(cause instanceof Error ? cause.message : "Error guardando el workspace");
          }
        });
    }, 350);

    return () => {
      window.clearTimeout(timer);
      controller.abort();
    };
  }, [workspace]);

  const setName = (name: string) => {
    setWorkspace((previous) => (previous ? { ...previous, name } : previous));
  };

  const updateInstitution = (institution: InstitutionDto) => {
    setWorkspace((previous) =>
      previous
        ? { ...previous, parameters: { ...previous.parameters, institution } }
        : previous,
    );
  };

  const updateCalendar = (calendar: CalendarDto) => {
    setWorkspace((previous) =>
      previous
        ? {
            ...previous,
            parameters: {
              ...previous.parameters,
              institution: { ...previous.parameters.institution, calendar },
            },
          }
        : previous,
    );
  };

  const updatePlan = (plan: WeeklyPlanDto) => {
    setWorkspace((previous) =>
      previous
        ? { ...previous, parameters: { ...previous.parameters, plan } }
        : previous,
    );
  };

  const replaceWorkspace = (response: WorkspaceResponse) => {
    lastSynced.current = paramsKey(
      response.name,
      response.parameters.institution,
      response.parameters.plan,
    );
    setWorkspace(response);
    setError(null);
    setLastSavedAt(new Date());
  };

  const reset = () => {
    setResetting(true);
    resetWorkspace()
      .then((response) => {
        lastSynced.current = paramsKey(
          response.name,
          response.parameters.institution,
          response.parameters.plan,
        );
        setWorkspace(response);
        setLastSavedAt(new Date());
        setError(null);
      })
      .catch((cause: unknown) => {
        setError(cause instanceof Error ? cause.message : "Error reiniciando el workspace");
      })
      .finally(() => setResetting(false));
  };

  return (
    <WorkspaceContext.Provider
      value={{
        workspace,
        loading,
        syncing,
        resetting,
        lastSavedAt,
        error,
        setName,
        updateInstitution,
        updateCalendar,
        updatePlan,
        replaceWorkspace,
        reset,
      }}
    >
      {children}
    </WorkspaceContext.Provider>
  );
}

export function useWorkspace(): WorkspaceContextValue {
  const context = useContext(WorkspaceContext);
  if (!context) {
    throw new Error("useWorkspace debe usarse dentro de WorkspaceProvider");
  }
  return context;
}
