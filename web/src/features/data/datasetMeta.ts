import type { Route } from "../../app/routes";
import type { WorkspaceResponse } from "../../workspace/types";

export type DatasetIconKind = "space" | "sheet" | "users";

export interface DatasetEntityMeta {
  count: number | null;
  plural: string;
  route: Route | null;
  icon: DatasetIconKind;
}

export function datasetEntityMeta(
  workspace: WorkspaceResponse,
  entity: string,
): DatasetEntityMeta {
  const { institution } = workspace.parameters;
  switch (entity) {
    case "teacher":
      return {
        count: institution.teachers.length,
        plural: "docentes",
        route: { page: "config", tab: "teachers" },
        icon: "users",
      };
    case "space":
      return {
        count: institution.spaces.length,
        plural: "espacios",
        route: { page: "config", tab: "spaces" },
        icon: "space",
      };
    case "demand":
      return {
        count: institution.demands.length,
        plural: "demandas",
        route: { page: "offer", step: "demand" },
        icon: "sheet",
      };
    case "subject":
      return {
        count: institution.subjects.length,
        plural: "materias",
        route: { page: "config", tab: "academic" },
        icon: "sheet",
      };
    case "program":
      return {
        count: institution.programs.length,
        plural: "carreras",
        route: { page: "config", tab: "academic" },
        icon: "sheet",
      };
    case "enrollment":
      return {
        count: institution.groups.filter((group) => group.enrolledStudents !== null).length,
        plural: "grupos con inscripción",
        route: { page: "offer", step: "groups" },
        icon: "sheet",
      };
    case "availability":
      return {
        count:
          institution.teachers.filter((teacher) => teacher.availability !== null).length +
          institution.spaces.filter((space) => space.availability !== null).length,
        plural: "recursos con disponibilidad",
        route: null,
        icon: "sheet",
      };
    case "planning":
      return {
        count: null,
        plural: "registros",
        route: { page: "offer", step: "demand" },
        icon: "users",
      };
    default:
      return {
        count: null,
        plural: "registros",
        route: null,
        icon: "users",
      };
  }
}
