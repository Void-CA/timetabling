export type Weekday =
  | "Monday"
  | "Tuesday"
  | "Wednesday"
  | "Thursday"
  | "Friday"
  | "Saturday"
  | "Sunday";

export type LunchPolicy = "always" | "requiredFrom6Hours" | "optional";

export interface ApiErrorResponse {
  error: {
    code: string;
    message: string;
    field?: string;
  };
}

export interface WorkspaceUpdateRequest {
  name?: string;
  expectedRevision: number;
  parameters: WorkspaceParametersDto;
}

export interface WorkspaceParametersDto {
  institution: InstitutionDto;
  plan: WeeklyPlanDto;
}

export type DataSourceKind =
  | "institutionalDocument"
  | "observation"
  | "inference"
  | "assumption";

export type ConfidenceLevel = "low" | "medium" | "high";

export interface DataSourceDto {
  kind: DataSourceKind;
  reference: string | null;
}

export interface ProvenanceRecordDto {
  source: DataSourceDto;
  confidence: ConfidenceLevel;
  note: string | null;
}

export interface WorkspaceResponse {
  id: string;
  name: string;
  storage: "sqlite" | "memory" | string;
  revision: number;
  provenance: Record<string, ProvenanceRecordDto>;
  parameters: WorkspaceParametersDto;
  results: WorkspaceResultsDto;
}

export interface WorkspaceResultsDto {
  temporal: TemporalResultsDto;
  validation: ValidationDto;
  schedule: ScheduleEntryDto[];
  evaluation: EvaluationDto;
}

export interface TemporalResultsDto {
  blocks: TemporalBlockDto[];
  report: TemporalReportDto;
  activeDays: TemporalDayViewDto[];
}

export type TemporalBlockKind =
  | "academic"
  | "break"
  | "eatingBreak"
  | "unavailable";

export interface TemporalBlockDto {
  start: string;
  end: string;
  kind: TemporalBlockKind;
  minutes: number;
}

export interface TemporalReportDto {
  totalSpanMinutes: number;
  temporalCapacityMinutes: number;
  utilization: number;
  breakMinutes: number;
  eatingBreakMinutes: number;
  unavailableMinutes: number;
  academicBlocks: number;
  academicWindows: number;
}

export interface TemporalDayViewDto {
  weekday: Weekday;
  reserved: ReservedWindowDto[];
}

export interface InstitutionDto {
  calendar: CalendarDto;
  areas: AreaDto[];
  subjects: SubjectDto[];
  programs: ProgramDto[];
  studyPlans: StudyPlanDto[];
  curriculum: CurriculumEntryDto[];
  cohorts: CohortDto[];
  studentGroups: StudentGroupDto[];
  spaces: SpaceDto[];
  teachers: TeacherDto[];
  sections: SectionDto[];
  sessionPolicy: SessionPolicyDto;
  loadPolicy: TeacherLoadPolicyDto;
}

export interface ProgramDto {
  id: string;
  name: string;
}

export interface StudyPlanDto {
  id: string;
  programId: string;
  name: string;
  levels: string[];
}

export interface CurriculumEntryDto {
  studyPlanId: string;
  level: number;
  subjectId: string;
  weeklyPeriods: number;
  requiredTags: string[];
  splitByGroup: boolean;
}

export interface SessionLayoutRuleDto {
  weeklyPeriods: number;
  layout: number[];
}

export interface SessionPolicyDto {
  layoutRules: SessionLayoutRuleDto[];
  maxSessionPeriods: number;
  alignedStartPeriods: number[];
  allowBreakCrossing: boolean;
  allowEatingBreakCrossing: boolean;
  distinctDaysThreshold: number | null;
}

export interface CalendarDto {
  pattern: DayPatternDto;
  excludedWeekdays: Weekday[];
  reserved: ReservedWindowDto[];
}

export interface DayPatternDto {
  start: string;
  end: string;
  periodMinutes: number;
  groupSize: number;
  lunchPolicy: LunchPolicy;
  pauses: PauseDto[];
}

export interface PauseDto {
  kind: "break" | "eatingBreak";
  minutes: number;
  startWindow?: PauseStartWindowDto;
}

export interface PauseStartWindowDto {
  earliest: string;
  latest: string;
}

export interface ReservedWindowDto {
  weekday: Weekday;
  start: string;
  end: string;
  purpose: string;
}

export interface AreaDto {
  id: string;
  name: string;
}

export interface SubjectDto {
  id: string;
  name: string;
  areaId: string;
}

export interface CohortDto {
  id: string;
  name: string;
  studyPlanId: string | null;
  level: number | null;
  students: number | null;
}

export interface StudentGroupDto {
  id: string;
  cohortId: string;
  size: number;
}

export interface AvailabilityWindowDto {
  weekday: Weekday;
  start: string;
  end: string;
}

export interface SpaceDto {
  id: string;
  name: string;
  capacity: number;
  tags: string[];
  availability: AvailabilityWindowDto[] | null;
}

export interface TeacherDto {
  id: string;
  name: string;
  areas: string[];
  availability: AvailabilityWindowDto[] | null;
  maxWeeklyPeriods: number | null;
}

export interface SectionDto {
  id: string;
  subjectId: string;
  studentGroupIds: string[];
  irregularStudents: number;
  weeklyPeriods: number;
  teacherId: string | null;
  requiredTags: string[];
  sessionLayoutOverride: number[] | null;
  allowSameDaySessions: boolean;
  exceptionReason: string | null;
}

export interface TeacherLoadPolicyDto {
  recommendedWeeklyPeriods: number;
  alertAfterWeeklyPeriods: number;
}

export interface WeeklyPlanDto {
  assignments: SessionAssignmentDto[];
}

export interface SessionAssignmentDto {
  sectionId: string;
  sessionIndex: number;
  weekday: Weekday;
  start: string;
  spaceId: string;
  teacherId: string;
}

export interface ValidationDto {
  valid: boolean;
  modelErrors: string[];
  violations: string[];
  unplaced: UnplacedSessionDto[];
}

export interface UnplacedSessionDto {
  sectionId: string;
  sessionIndex: number;
  periods: number;
}

export interface ScheduleEntryDto {
  sectionId: string;
  subjectId: string | null;
  sessionIndex: number;
  weekday: Weekday;
  start: string;
  end: string | null;
  periods: number | null;
  spaceId: string;
  teacherId: string;
  groupIds: string[];
}

export interface EvaluationDto {
  demand: DemandDto;
  teacherLoads: TeacherLoadDto[];
  teacherGroupPreferences: TeacherGroupPreferenceDto[];
  coverage: SectionCoverageDto[];
  spaceUtilization: SpaceUtilizationDto[];
  teacherUtilization: TeacherUtilizationDto[];
  slotUsage: SlotUsageDto[];
  availabilityBounds: AvailabilityBoundsDto;
}

export interface DemandDto {
  requiredSessions: number;
  scheduledSessions: number;
  unplacedSessions: number;
  requiredPeriods: number;
  scheduledPeriods: number;
  unplacedPeriods: number;
  completionRatio: number;
}

export interface TeacherLoadDto {
  teacherId: string;
  periods: number;
  status: "withinRecommended" | "aboveRecommended" | "alert";
}

export interface TeacherGroupPreferenceDto {
  teacherId: string;
  studentGroupId: string;
  subjectIds: string[];
}

export interface SectionCoverageDto {
  sectionId: string;
  subjectId: string;
  requiredSessions: number;
  scheduledSessions: number;
  unplacedSessions: number;
  requiredPeriods: number;
  scheduledPeriods: number;
  unplacedPeriods: number;
  completionRatio: number;
}

export interface SpaceUtilizationDto {
  spaceId: string;
  usedPeriods: number;
  availablePeriods: number;
  ratio: number;
}

export interface TeacherUtilizationDto {
  teacherId: string;
  usedPeriods: number;
  availablePeriods: number;
  ratio: number;
}

export interface SlotUsageDto {
  weekday: Weekday;
  start: string;
  end: string;
  sessions: number;
}

export interface AvailabilityBoundsDto {
  spacePeriodBound: number;
  teacherPeriodBound: number;
  peakSpaceBound: number;
  peakTeacherBound: number;
}

export interface ProjectedChangeDto {
  action: "create" | "update" | "remove" | string;
  entity: string;
  id: string;
  detail: string;
}

export interface GenerationPreviewDto {
  changes: ProjectedChangeDto[];
  warnings: string[];
}

export interface GenerationResponse {
  dryRun: boolean;
  preview: GenerationPreviewDto;
  workspace: WorkspaceResponse;
}

export interface ImportIssueDto {
  row: number | null;
  column: string | null;
  message: string;
}

export interface ImportResponse {
  applied: boolean;
  target: string;
  changes: ProjectedChangeDto[];
  warnings: string[];
  errors: ImportIssueDto[];
  workspace: WorkspaceResponse;
}
