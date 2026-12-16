export type Weekday =
  | "Monday"
  | "Tuesday"
  | "Wednesday"
  | "Thursday"
  | "Friday"
  | "Saturday";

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
  parameters: WorkspaceParametersDto;
}

export interface WorkspaceParametersDto {
  institution: InstitutionDto;
  plan: WeeklyPlanDto;
}

export interface WorkspaceResponse {
  id: string;
  name: string;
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
  patterns: Record<string, TemporalPatternPreviewDto>;
  byDay: Partial<Record<Weekday, TemporalDayViewDto>>;
}

export interface TemporalPatternPreviewDto {
  blocks: TemporalBlockDto[];
  report: TemporalReportDto;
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
  academicCapacityMinutes: number;
  utilization: number;
  breakMinutes: number;
  eatingBreakMinutes: number;
  unavailableMinutes: number;
  academicBlocks: number;
  capacityWindows: number;
}

export interface TemporalDayViewDto {
  pattern: string;
  reserved: ReservedWindowDto[];
}

export interface InstitutionDto {
  calendar: CalendarDto;
  areas: AreaDto[];
  subjects: SubjectDto[];
  cohorts: CohortDto[];
  studentGroups: StudentGroupDto[];
  spaces: SpaceDto[];
  teachers: TeacherDto[];
  sections: SectionDto[];
  loadPolicy: TeacherLoadPolicyDto;
}

export interface CalendarDto {
  patterns: Record<string, DayPatternDto>;
  week: Partial<Record<Weekday, string>>;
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
  startWindow?: WindowDto;
}

export interface WindowDto {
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
  capacity: CapacityDto;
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

export interface CapacityDto {
  requiredPeriods: number;
  scheduledPeriods: number;
  spacePeriodCapacity: number;
  teacherPeriodCapacity: number;
  peakSpaceCapacity: number;
  peakTeacherCapacity: number;
}
