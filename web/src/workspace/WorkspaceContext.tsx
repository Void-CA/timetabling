import {
  createContext,
  useCallback,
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
  SpatialLayoutDto,
  WeeklyPlanDto,
  WorkspaceResponse,
} from "./types";

interface WorkspaceContextValue {
  workspace: WorkspaceResponse | null;
  loading: boolean;
  syncing: boolean;
  reloading: boolean;
  resetting: boolean;
  lastSavedAt: Date | null;
  error: string | null;
  canUndo: boolean;
  focusGroupId: string | null;
  setName: (name: string) => void;
  updateInstitution: (institution: InstitutionDto) => void;
  updateCalendar: (calendar: CalendarDto) => void;
  updatePlan: (plan: WeeklyPlanDto) => void;
  updateSpatialLayout: (spatialLayout: SpatialLayoutDto) => void;
  replaceWorkspace: (response: WorkspaceResponse) => void;
  reset: () => void;
  reload: () => void;
  undo: () => void;
  focusGroup: (groupId: string) => void;
  clearFocusGroup: () => void;
}

interface Snapshot {
  name: string;
  institution: InstitutionDto;
  plan: WeeklyPlanDto;
  spatialLayout: SpatialLayoutDto | null;
}

const WorkspaceContext = createContext<WorkspaceContextValue | null>(null);

function paramsKey(
  name: string,
  institution: InstitutionDto,
  plan: WeeklyPlanDto,
  spatialLayout?: SpatialLayoutDto | null,
): string {
  return JSON.stringify({ name, institution, plan, spatialLayout: spatialLayout ?? null });
}

const HISTORY_LIMIT = 30;
const HISTORY_BURST_MS = 800;

export function WorkspaceProvider({ children }: { children: ReactNode }) {
  const [workspace, setWorkspace] = useState<WorkspaceResponse | null>(null);
  const [loading, setLoading] = useState(true);
  const [syncing, setSyncing] = useState(false);
  const [reloading, setReloading] = useState(false);
  const [resetting, setResetting] = useState(false);
  const [lastSavedAt, setLastSavedAt] = useState<Date | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [canUndo, setCanUndo] = useState(false);
  const [focusGroupId, setFocusGroupId] = useState<string | null>(null);
  const lastSynced = useRef("");
  const workspaceRef = useRef<WorkspaceResponse | null>(null);
  const historyRef = useRef<Snapshot[]>([]);
  const lastHistoryAt = useRef(0);
  const lastHistoryKind = useRef("");

  useEffect(() => {
    workspaceRef.current = workspace;
  }, [workspace]);

  const recordSnapshot = useCallback((current: WorkspaceResponse, kind: string) => {
    const now = Date.now();
    const withinBurst = now - lastHistoryAt.current < HISTORY_BURST_MS && lastHistoryKind.current === kind;
    lastHistoryAt.current = now;
    lastHistoryKind.current = kind;
    if (withinBurst) return;

    historyRef.current.push({
      name: current.name,
      institution: current.parameters.institution,
      plan: current.parameters.plan,
      spatialLayout: current.parameters.spatialLayout ?? null,
    });
    if (historyRef.current.length > HISTORY_LIMIT) historyRef.current.shift();
    setCanUndo(true);
  }, []);

  const clearHistory = useCallback(() => {
    historyRef.current = [];
    lastHistoryAt.current = 0;
    lastHistoryKind.current = "";
    setCanUndo(false);
  }, []);

  useEffect(() => {
    const controller = new AbortController();
    setLoading(true);

    fetchWorkspace(controller.signal)
      .then((response) => {
        lastSynced.current = paramsKey(
          response.name,
          response.parameters.institution,
          response.parameters.plan,
          response.parameters.spatialLayout,
        );
        clearHistory();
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
  }, [clearHistory]);

  useEffect(() => {
    if (!workspace) return;
    const { institution, plan, spatialLayout } = workspace.parameters;
    const key = paramsKey(workspace.name, institution, plan, spatialLayout);
    if (key === lastSynced.current) return;

    const controller = new AbortController();
    const timer = window.setTimeout(() => {
      setSyncing(true);
      saveWorkspace(
        {
          name: workspace.name,
          expectedRevision: workspace.revision,
          parameters: { institution, plan, spatialLayout },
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
    const current = workspaceRef.current;
    if (current) recordSnapshot(current, "name");
    setWorkspace((previous) => (previous ? { ...previous, name } : previous));
  };

  const updateInstitution = (institution: InstitutionDto) => {
    const current = workspaceRef.current;
    if (current) recordSnapshot(current, "institution");
    setWorkspace((previous) =>
      previous
        ? { ...previous, parameters: { ...previous.parameters, institution } }
        : previous,
    );
  };

  const updateCalendar = (calendar: CalendarDto) => {
    const current = workspaceRef.current;
    if (current) recordSnapshot(current, "calendar");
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
    const current = workspaceRef.current;
    if (current) recordSnapshot(current, "plan");
    setWorkspace((previous) =>
      previous
        ? { ...previous, parameters: { ...previous.parameters, plan } }
        : previous,
    );
  };

  const updateSpatialLayout = (spatialLayout: SpatialLayoutDto) => {
    const current = workspaceRef.current;
    if (current) recordSnapshot(current, "spatial");
    setWorkspace((previous) =>
      previous
        ? { ...previous, parameters: { ...previous.parameters, spatialLayout } }
        : previous,
    );
  };

  const replaceWorkspace = (response: WorkspaceResponse) => {
    lastSynced.current = paramsKey(
      response.name,
      response.parameters.institution,
      response.parameters.plan,
      response.parameters.spatialLayout,
    );
    clearHistory();
    setWorkspace(response);
    setError(null);
    setLastSavedAt(new Date());
  };

  const undo = () => {
    const snapshot = historyRef.current.pop();
    if (!snapshot) return;
    setCanUndo(historyRef.current.length > 0);
    lastHistoryAt.current = 0;
    lastHistoryKind.current = "";
    setWorkspace((previous) =>
      previous
        ? {
            ...previous,
            name: snapshot.name,
            parameters: {
              ...previous.parameters,
              institution: snapshot.institution,
              plan: snapshot.plan,
              spatialLayout: snapshot.spatialLayout,
            },
          }
        : previous,
    );
  };

  const reset = () => {
    setResetting(true);
    resetWorkspace()
      .then((response) => {
        lastSynced.current = paramsKey(
          response.name,
          response.parameters.institution,
          response.parameters.plan,
          response.parameters.spatialLayout,
        );
        clearHistory();
        setWorkspace(response);
        setLastSavedAt(new Date());
        setError(null);
      })
      .catch((cause: unknown) => {
        setError(cause instanceof Error ? cause.message : "Error reiniciando el workspace");
      })
      .finally(() => setResetting(false));
  };

  const reload = () => {
    setReloading(true);
    fetchWorkspace()
      .then((response) => {
        lastSynced.current = paramsKey(
          response.name,
          response.parameters.institution,
          response.parameters.plan,
          response.parameters.spatialLayout,
        );
        clearHistory();
        setWorkspace(response);
        setLastSavedAt(new Date());
        setError(null);
      })
      .catch((cause: unknown) => {
        setError(cause instanceof Error ? cause.message : "Error recargando el workspace");
      })
      .finally(() => setReloading(false));
  };

  const focusGroup = useCallback((groupId: string) => {
    setFocusGroupId(groupId);
  }, []);

  const clearFocusGroup = useCallback(() => {
    setFocusGroupId(null);
  }, []);

  return (
    <WorkspaceContext.Provider
      value={{
        workspace,
        loading,
        syncing,
        reloading,
        resetting,
        lastSavedAt,
        error,
        canUndo,
        focusGroupId,
        setName,
        updateInstitution,
        updateCalendar,
        updatePlan,
        updateSpatialLayout,
        replaceWorkspace,
        reset,
        reload,
        undo,
        focusGroup,
        clearFocusGroup,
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
