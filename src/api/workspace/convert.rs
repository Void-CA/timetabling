use std::collections::BTreeMap;

use crate::evaluation::DayScheduleReport;
use crate::institution::evaluation::{
    AvailabilityBoundSummary, DemandSummary, EvaluationReport, SectionCoverage, SlotUsage,
    SpaceUtilization, TeacherGroupPreference, TeacherLoad, TeacherLoadStatus, TeacherUtilization,
    evaluate_plan,
};
use crate::institution::model::{
    Area, AvailabilityWindow, Cohort, CurriculumEntry, Institution, Program, Section,
    SessionLayoutRule, SessionPolicy, Space, StudentGroup, StudyPlan, Subject, Teacher,
    TeacherLoadPolicy,
};
use crate::institution::plan::{SessionAssignment, WeeklyPlan};
use crate::institution::validation::{
    ModelError, ValidationReport, Validator, resolve_session_span_bounds,
};
use crate::temporal::pattern::DayPattern;
use crate::temporal::template::{DayTemplate, PauseRule};
use crate::temporal::time::DTimeSpan;
use crate::temporal::week::{ReservedWindow, WeekCalendar, Weekday};
use crate::workspace::{
    ChangeAction, ConfidenceLevel, DataSourceKind, GenerationPreview, ImportIssue, ProjectedChange,
    ProvenanceRecord, ProvenanceRegistry, Workspace, WorkspaceRecord,
};

use super::dto::{
    AreaDto, AvailabilityBoundsResponse, AvailabilityWindowDto, CalendarDto, CohortDto,
    CurriculumEntryDto, DataSourceResponse, DayPatternDto, DemandResponse, EvaluationResponse,
    GenerationPreviewResponse, ImportIssueResponse, InstitutionDto, PauseDto, PauseStartWindowDto,
    ProgramDto, ProjectedChangeResponse, ProvenanceRecordResponse, ReservedWindowDto,
    ScheduleEntryResponse, SectionCoverageResponse, SectionDto, SessionAssignmentDto,
    SessionLayoutRuleDto, SessionPolicyDto, SlotUsageResponse, SpaceDto, SpaceUtilizationResponse,
    StudentGroupDto, StudyPlanDto, SubjectDto, TeacherDto, TeacherGroupPreferenceResponse,
    TeacherLoadPolicyDto, TeacherLoadResponse, TeacherUtilizationResponse, TemporalBlockDto,
    TemporalDayViewDto, TemporalReportDto, TemporalResultsDto, UnplacedSessionResponse,
    ValidationResponse, WeeklyPlanDto, WorkspaceParametersDto, WorkspaceResponse,
    WorkspaceResultsDto,
};
use crate::api::common::{
    block_kind_name, lunch_policy_name, map_template_error, parse_lunch_policy, parse_pause_parts,
    parse_time, parse_weekday,
};
use crate::api::error::ApiError;

pub(super) fn workspace_response(
    record: &WorkspaceRecord,
    storage: &'static str,
) -> WorkspaceResponse {
    let workspace = &record.workspace;
    let validation = Validator::validate_plan(&workspace.institution, &workspace.plan);
    let evaluation = evaluate_plan(&workspace.institution, &workspace.plan);

    WorkspaceResponse {
        id: workspace.id.clone(),
        name: workspace.name.clone(),
        storage: storage.to_string(),
        revision: record.revision,
        provenance: provenance_to_dto(&workspace.provenance),
        parameters: WorkspaceParametersDto {
            institution: institution_to_dto(&workspace.institution),
            plan: plan_to_dto(&workspace.plan),
        },
        results: WorkspaceResultsDto {
            temporal: temporal_results_to_dto(workspace),
            validation: validation_to_dto(&validation),
            schedule: schedule_to_dto(workspace),
            evaluation: evaluation_to_dto(&evaluation),
        },
    }
}

pub(super) fn institution_from_dto(dto: InstitutionDto) -> Result<Institution, ApiError> {
    let calendar = calendar_from_dto(dto.calendar)?;
    let session_policy = session_policy_from_dto(dto.session_policy);
    let policy = TeacherLoadPolicy {
        recommended_weekly_periods: dto.load_policy.recommended_weekly_periods,
        alert_after_weekly_periods: dto.load_policy.alert_after_weekly_periods,
    };
    let mut builder = Institution::builder(calendar)
        .session_policy(session_policy)
        .load_policy(policy);

    for area in dto.areas {
        builder = builder.area(Area::new(area.id, area.name).map_err(model_error_to_api)?);
    }

    for subject in dto.subjects {
        builder = builder.subject(
            Subject::new(subject.id, subject.name, subject.area_id).map_err(model_error_to_api)?,
        );
    }

    for program in dto.programs {
        builder =
            builder.program(Program::new(program.id, program.name).map_err(model_error_to_api)?);
    }

    for study_plan in dto.study_plans {
        builder = builder.study_plan(
            StudyPlan::new(
                study_plan.id,
                study_plan.program_id,
                study_plan.name,
                study_plan.levels,
            )
            .map_err(model_error_to_api)?,
        );
    }

    for entry in dto.curriculum {
        builder = builder.curriculum_entry(CurriculumEntry::new(
            entry.study_plan_id,
            entry.level,
            entry.subject_id,
            entry.weekly_periods,
            entry.required_tags,
            entry.split_by_group,
        ));
    }

    for cohort in dto.cohorts {
        let mut built = Cohort::new(cohort.id, cohort.name).map_err(model_error_to_api)?;
        built.study_plan_id = cohort.study_plan_id;
        built.level = cohort.level;
        built.students = cohort.students;
        builder = builder.cohort(built);
    }

    for group in dto.student_groups {
        builder = builder.student_group(
            StudentGroup::new(group.id, group.cohort_id, group.size).map_err(model_error_to_api)?,
        );
    }

    for space in dto.spaces {
        let availability = availability_from_dto(space.availability)?;
        builder = builder.space(
            Space::new(
                space.id,
                space.name,
                space.capacity,
                space.tags,
                availability,
            )
            .map_err(model_error_to_api)?,
        );
    }

    for teacher in dto.teachers {
        let availability = availability_from_dto(teacher.availability)?;
        builder = builder.teacher(
            Teacher::new(
                teacher.id,
                teacher.name,
                teacher.areas,
                availability,
                teacher.max_weekly_periods,
            )
            .map_err(model_error_to_api)?,
        );
    }

    for section in dto.sections {
        let mut built = Section::new(
            section.id,
            section.subject_id,
            section.student_group_ids,
            section.irregular_students,
            section.weekly_periods,
            section.teacher_id,
            section.required_tags,
        )
        .map_err(model_error_to_api)?;

        if let Some(layout) = section.session_layout_override {
            built = built.with_session_layout_override(layout);
        }

        if section.allow_same_day_sessions {
            built = built.with_same_day_sessions(true);
        }

        if let Some(reason) = section.exception_reason {
            built = built.with_exception_reason(reason);
        }

        builder = builder.section(built);
    }

    builder.build().map_err(|errors| {
        ApiError::validation(
            "invalid_institution",
            errors
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("; "),
            "institution",
        )
    })
}

pub(super) fn plan_from_dto(dto: WeeklyPlanDto) -> Result<WeeklyPlan, ApiError> {
    let mut assignments = Vec::with_capacity(dto.assignments.len());

    for assignment in dto.assignments {
        assignments.push(SessionAssignment::new(
            assignment.section_id,
            assignment.session_index,
            parse_weekday(&assignment.weekday)?,
            parse_time(&assignment.start, "plan.assignments.start")?,
            assignment.space_id,
            assignment.teacher_id,
        ));
    }

    Ok(WeeklyPlan::new(assignments))
}

fn model_error_to_api(error: ModelError) -> ApiError {
    ApiError::validation("invalid_model", error.to_string(), "institution")
}

fn calendar_from_dto(dto: CalendarDto) -> Result<WeekCalendar, ApiError> {
    let template = day_template_from_dto(dto.pattern)?;
    let pattern = DayPattern::new(template).map_err(map_template_error)?;
    let mut excluded = Vec::with_capacity(dto.excluded_weekdays.len());

    for weekday_name in dto.excluded_weekdays {
        excluded.push(parse_weekday(&weekday_name)?);
    }

    let mut reserved = Vec::with_capacity(dto.reserved.len());

    for window in dto.reserved {
        reserved.push(ReservedWindow::new(
            parse_weekday(&window.weekday)?,
            parse_time(&window.start, "calendar.reserved.start")?,
            parse_time(&window.end, "calendar.reserved.end")?,
            window.purpose,
        ));
    }

    Ok(WeekCalendar::new(pattern, excluded).with_reserved(reserved))
}

fn session_policy_from_dto(dto: SessionPolicyDto) -> SessionPolicy {
    SessionPolicy {
        layout_rules: dto
            .layout_rules
            .into_iter()
            .map(|rule| SessionLayoutRule {
                weekly_periods: rule.weekly_periods,
                layout: rule.layout,
            })
            .collect(),
        max_session_periods: dto.max_session_periods,
        aligned_start_periods: dto.aligned_start_periods,
        allow_break_crossing: dto.allow_break_crossing,
        allow_eating_break_crossing: dto.allow_eating_break_crossing,
        distinct_days_threshold: dto.distinct_days_threshold,
    }
}

fn session_policy_to_dto(policy: &SessionPolicy) -> SessionPolicyDto {
    SessionPolicyDto {
        layout_rules: policy
            .layout_rules
            .iter()
            .map(|rule| SessionLayoutRuleDto {
                weekly_periods: rule.weekly_periods,
                layout: rule.layout.clone(),
            })
            .collect(),
        max_session_periods: policy.max_session_periods,
        aligned_start_periods: policy.aligned_start_periods.clone(),
        allow_break_crossing: policy.allow_break_crossing,
        allow_eating_break_crossing: policy.allow_eating_break_crossing,
        distinct_days_threshold: policy.distinct_days_threshold,
    }
}

fn day_template_from_dto(dto: DayPatternDto) -> Result<DayTemplate, ApiError> {
    let start = parse_time(&dto.start, "calendar.patterns.start")?;
    let end = parse_time(&dto.end, "calendar.patterns.end")?;
    let period = DTimeSpan::checked_from_minutes(dto.period_minutes).ok_or_else(|| {
        ApiError::validation(
            "invalid_period",
            "la duración del período es inválida",
            "calendar.patterns.periodMinutes",
        )
    })?;
    let pauses = dto
        .pauses
        .iter()
        .map(|pause| {
            let window = pause
                .start_window
                .as_ref()
                .map(|window| (window.earliest.as_str(), window.latest.as_str()));
            parse_pause_parts(&pause.kind, pause.minutes, window)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let lunch_policy = parse_lunch_policy(Some(dto.lunch_policy.as_str()))?;

    DayTemplate::new(start, end, period, dto.group_size, pauses)
        .map(|template| template.with_lunch_policy(lunch_policy))
        .map_err(map_template_error)
}

fn availability_from_dto(
    dto: Option<Vec<AvailabilityWindowDto>>,
) -> Result<Option<Vec<AvailabilityWindow>>, ApiError> {
    let Some(windows) = dto else {
        return Ok(None);
    };

    let mut result = Vec::with_capacity(windows.len());

    for window in windows {
        result.push(
            AvailabilityWindow::new(
                parse_weekday(&window.weekday)?,
                parse_time(&window.start, "availability.start")?,
                parse_time(&window.end, "availability.end")?,
            )
            .map_err(model_error_to_api)?,
        );
    }

    Ok(Some(result))
}

fn institution_to_dto(institution: &Institution) -> InstitutionDto {
    InstitutionDto {
        calendar: calendar_to_dto(&institution.calendar),
        areas: institution
            .areas
            .iter()
            .map(|area| AreaDto {
                id: area.id.clone(),
                name: area.name.clone(),
            })
            .collect(),
        subjects: institution
            .subjects
            .iter()
            .map(|subject| SubjectDto {
                id: subject.id.clone(),
                name: subject.name.clone(),
                area_id: subject.area_id.clone(),
            })
            .collect(),
        programs: institution
            .programs
            .iter()
            .map(|program| ProgramDto {
                id: program.id.clone(),
                name: program.name.clone(),
            })
            .collect(),
        study_plans: institution
            .study_plans
            .iter()
            .map(|plan| StudyPlanDto {
                id: plan.id.clone(),
                program_id: plan.program_id.clone(),
                name: plan.name.clone(),
                levels: plan.levels.clone(),
            })
            .collect(),
        curriculum: institution
            .curriculum
            .iter()
            .map(|entry| CurriculumEntryDto {
                study_plan_id: entry.study_plan_id.clone(),
                level: entry.level,
                subject_id: entry.subject_id.clone(),
                weekly_periods: entry.weekly_periods,
                required_tags: entry.required_tags.iter().cloned().collect(),
                split_by_group: entry.split_by_group,
            })
            .collect(),
        cohorts: institution
            .cohorts
            .iter()
            .map(|cohort| CohortDto {
                id: cohort.id.clone(),
                name: cohort.name.clone(),
                study_plan_id: cohort.study_plan_id.clone(),
                level: cohort.level,
                students: cohort.students,
            })
            .collect(),
        student_groups: institution
            .student_groups
            .iter()
            .map(|group| StudentGroupDto {
                id: group.id.clone(),
                cohort_id: group.cohort_id.clone(),
                size: group.size,
            })
            .collect(),
        spaces: institution
            .spaces
            .iter()
            .map(|space| SpaceDto {
                id: space.id.clone(),
                name: space.name.clone(),
                capacity: space.capacity,
                tags: space.tags.iter().cloned().collect(),
                availability: availability_to_dto(space.availability.as_deref()),
            })
            .collect(),
        teachers: institution
            .teachers
            .iter()
            .map(|teacher| TeacherDto {
                id: teacher.id.clone(),
                name: teacher.name.clone(),
                areas: teacher.areas.iter().cloned().collect(),
                availability: availability_to_dto(teacher.availability.as_deref()),
                max_weekly_periods: teacher.max_weekly_periods,
            })
            .collect(),
        sections: institution
            .sections
            .iter()
            .map(|section| SectionDto {
                id: section.id.clone(),
                subject_id: section.subject_id.clone(),
                student_group_ids: section.student_group_ids.clone(),
                irregular_students: section.irregular_students,
                weekly_periods: section.weekly_periods,
                teacher_id: section.teacher_id.clone(),
                required_tags: section.required_tags.iter().cloned().collect(),
                session_layout_override: section.session_layout_override.clone(),
                allow_same_day_sessions: section.allow_same_day_sessions,
                exception_reason: section.exception_reason.clone(),
            })
            .collect(),
        session_policy: session_policy_to_dto(&institution.session_policy),
        load_policy: TeacherLoadPolicyDto {
            recommended_weekly_periods: institution.load_policy.recommended_weekly_periods,
            alert_after_weekly_periods: institution.load_policy.alert_after_weekly_periods,
        },
    }
}

fn calendar_to_dto(calendar: &WeekCalendar) -> CalendarDto {
    let excluded_weekdays = calendar
        .excluded_weekdays()
        .map(|weekday| weekday.name().to_string())
        .collect();
    let reserved = calendar
        .reserved()
        .iter()
        .map(|window| ReservedWindowDto {
            weekday: window.weekday.name().to_string(),
            start: window.start.to_string(),
            end: window.end.to_string(),
            purpose: window.purpose.clone(),
        })
        .collect();

    CalendarDto {
        pattern: day_template_to_pattern_dto(calendar.pattern().template()),
        excluded_weekdays,
        reserved,
    }
}

fn day_template_to_pattern_dto(template: &DayTemplate) -> DayPatternDto {
    DayPatternDto {
        start: template.start().to_string(),
        end: template.end().to_string(),
        period_minutes: template.period().as_minutes(),
        group_size: template.group_size(),
        lunch_policy: lunch_policy_name(template.lunch_policy()).to_string(),
        pauses: template.pauses().iter().map(pause_to_dto).collect(),
    }
}

fn pause_to_dto(pause: &PauseRule) -> PauseDto {
    PauseDto {
        kind: block_kind_name(pause.kind()).to_string(),
        minutes: pause.duration().as_minutes(),
        start_window: pause.window().map(|window| PauseStartWindowDto {
            earliest: window.earliest().to_string(),
            latest: window.latest().to_string(),
        }),
    }
}

fn availability_to_dto(
    windows: Option<&[AvailabilityWindow]>,
) -> Option<Vec<AvailabilityWindowDto>> {
    windows.map(|windows| {
        windows
            .iter()
            .map(|window| AvailabilityWindowDto {
                weekday: window.weekday.name().to_string(),
                start: window.start.to_string(),
                end: window.end.to_string(),
            })
            .collect()
    })
}

fn plan_to_dto(plan: &WeeklyPlan) -> WeeklyPlanDto {
    WeeklyPlanDto {
        assignments: plan
            .assignments()
            .iter()
            .map(|assignment| SessionAssignmentDto {
                section_id: assignment.section_id.clone(),
                session_index: assignment.session_index,
                weekday: assignment.weekday.name().to_string(),
                start: assignment.start.to_string(),
                space_id: assignment.space_id.clone(),
                teacher_id: assignment.teacher_id.clone(),
            })
            .collect(),
    }
}

fn temporal_results_to_dto(workspace: &Workspace) -> TemporalResultsDto {
    let calendar = &workspace.institution.calendar;
    let schedule = calendar.pattern().schedule();
    let report = DayScheduleReport::from_schedule(schedule);
    let blocks = schedule
        .blocks()
        .iter()
        .map(|block| TemporalBlockDto {
            start: block.start().to_string(),
            end: block.end().to_string(),
            kind: block_kind_name(block.kind()).to_string(),
            minutes: block.duration().as_minutes(),
        })
        .collect();

    let active_days = calendar
        .active_weekdays()
        .map(|weekday| TemporalDayViewDto {
            weekday: weekday.name().to_string(),
            reserved: calendar
                .reserved()
                .iter()
                .filter(|window| window.weekday == weekday)
                .map(|window| ReservedWindowDto {
                    weekday: window.weekday.name().to_string(),
                    start: window.start.to_string(),
                    end: window.end.to_string(),
                    purpose: window.purpose.clone(),
                })
                .collect(),
        })
        .collect();

    TemporalResultsDto {
        blocks,
        report: TemporalReportDto {
            total_span_minutes: report.total_span.as_minutes(),
            temporal_capacity_minutes: report.academic_time.as_minutes(),
            utilization: report.utilization,
            break_minutes: report.break_time.as_minutes(),
            eating_break_minutes: report.eating_break_time.as_minutes(),
            unavailable_minutes: report.unavailable_time.as_minutes(),
            academic_blocks: report.academic_blocks,
            academic_windows: report.academic_windows,
        },
        active_days,
    }
}

fn validation_to_dto(report: &ValidationReport) -> ValidationResponse {
    ValidationResponse {
        valid: report.is_valid(),
        model_errors: report
            .model_errors
            .iter()
            .map(ToString::to_string)
            .collect(),
        violations: report.violations.iter().map(ToString::to_string).collect(),
        unplaced: report
            .unplaced
            .iter()
            .map(|unplaced| UnplacedSessionResponse {
                section_id: unplaced.section_id.clone(),
                session_index: unplaced.session_index,
                periods: unplaced.periods,
            })
            .collect(),
    }
}

fn evaluation_to_dto(report: &EvaluationReport) -> EvaluationResponse {
    EvaluationResponse {
        demand: demand_to_dto(&report.demand),
        teacher_loads: report
            .teacher_loads
            .iter()
            .map(teacher_load_to_dto)
            .collect(),
        teacher_group_preferences: report
            .teacher_group_preferences
            .iter()
            .map(teacher_group_preference_to_dto)
            .collect(),
        coverage: report.coverage.iter().map(coverage_to_dto).collect(),
        space_utilization: report
            .space_utilization
            .iter()
            .map(space_utilization_to_dto)
            .collect(),
        teacher_utilization: report
            .teacher_utilization
            .iter()
            .map(teacher_utilization_to_dto)
            .collect(),
        slot_usage: report.slot_usage.iter().map(slot_usage_to_dto).collect(),
        availability_bounds: availability_bounds_to_dto(&report.availability_bounds),
    }
}

fn demand_to_dto(summary: &DemandSummary) -> DemandResponse {
    DemandResponse {
        required_sessions: summary.required_sessions,
        scheduled_sessions: summary.scheduled_sessions,
        unplaced_sessions: summary.unplaced_sessions,
        required_periods: summary.required_periods,
        scheduled_periods: summary.scheduled_periods,
        unplaced_periods: summary.unplaced_periods,
        completion_ratio: summary.completion_ratio,
    }
}

fn teacher_load_to_dto(load: &TeacherLoad) -> TeacherLoadResponse {
    let status = match load.status {
        TeacherLoadStatus::WithinRecommended => "withinRecommended",
        TeacherLoadStatus::AboveRecommended => "aboveRecommended",
        TeacherLoadStatus::Alert => "alert",
    };

    TeacherLoadResponse {
        teacher_id: load.teacher_id.clone(),
        periods: load.periods,
        status: status.to_string(),
    }
}

fn teacher_group_preference_to_dto(
    preference: &TeacherGroupPreference,
) -> TeacherGroupPreferenceResponse {
    TeacherGroupPreferenceResponse {
        teacher_id: preference.teacher_id.clone(),
        student_group_id: preference.student_group_id.clone(),
        subject_ids: preference.subject_ids.clone(),
    }
}

fn coverage_to_dto(coverage: &SectionCoverage) -> SectionCoverageResponse {
    SectionCoverageResponse {
        section_id: coverage.section_id.clone(),
        subject_id: coverage.subject_id.clone(),
        required_sessions: coverage.required_sessions,
        scheduled_sessions: coverage.scheduled_sessions,
        unplaced_sessions: coverage.unplaced_sessions,
        required_periods: coverage.required_periods,
        scheduled_periods: coverage.scheduled_periods,
        unplaced_periods: coverage.unplaced_periods,
        completion_ratio: coverage.completion_ratio,
    }
}

fn space_utilization_to_dto(space: &SpaceUtilization) -> SpaceUtilizationResponse {
    SpaceUtilizationResponse {
        space_id: space.space_id.clone(),
        used_periods: space.used_periods,
        available_periods: space.available_periods,
        ratio: space.ratio,
    }
}

fn teacher_utilization_to_dto(teacher: &TeacherUtilization) -> TeacherUtilizationResponse {
    TeacherUtilizationResponse {
        teacher_id: teacher.teacher_id.clone(),
        used_periods: teacher.used_periods,
        available_periods: teacher.available_periods,
        ratio: teacher.ratio,
    }
}

fn slot_usage_to_dto(slot: &SlotUsage) -> SlotUsageResponse {
    SlotUsageResponse {
        weekday: slot.weekday.name().to_string(),
        start: slot.start.to_string(),
        end: slot.end.to_string(),
        sessions: slot.sessions,
    }
}

fn availability_bounds_to_dto(bounds: &AvailabilityBoundSummary) -> AvailabilityBoundsResponse {
    AvailabilityBoundsResponse {
        space_period_bound: bounds.space_period_bound,
        teacher_period_bound: bounds.teacher_period_bound,
        peak_space_bound: bounds.peak_space_bound,
        peak_teacher_bound: bounds.peak_teacher_bound,
    }
}

fn schedule_to_dto(workspace: &Workspace) -> Vec<ScheduleEntryResponse> {
    let mut entries: Vec<(
        Weekday,
        crate::temporal::DTime,
        String,
        usize,
        ScheduleEntryResponse,
    )> = Vec::new();

    for assignment in workspace.plan.assignments() {
        let section = workspace.institution.section(&assignment.section_id);
        let policy = &workspace.institution.session_policy;
        let periods = section
            .and_then(|section| section.session_layout_with(policy))
            .and_then(|layout| layout.get(assignment.session_index).copied());
        let end = periods
            .and_then(|periods| {
                resolve_session_span_bounds(
                    &workspace.institution.calendar,
                    policy,
                    assignment.weekday,
                    assignment.start,
                    periods,
                )
            })
            .map(|(_, end)| end.to_string());

        let entry = ScheduleEntryResponse {
            section_id: assignment.section_id.clone(),
            subject_id: section.map(|section| section.subject_id.clone()),
            session_index: assignment.session_index,
            weekday: assignment.weekday.name().to_string(),
            start: assignment.start.to_string(),
            end,
            periods,
            space_id: assignment.space_id.clone(),
            teacher_id: assignment.teacher_id.clone(),
            group_ids: section
                .map(|section| section.student_group_ids.clone())
                .unwrap_or_default(),
        };

        entries.push((
            assignment.weekday,
            assignment.start,
            assignment.section_id.clone(),
            assignment.session_index,
            entry,
        ));
    }

    entries.sort_by(|left, right| {
        left.0
            .cmp(&right.0)
            .then_with(|| left.1.cmp(&right.1))
            .then_with(|| left.2.cmp(&right.2))
            .then_with(|| left.3.cmp(&right.3))
    });

    entries
        .into_iter()
        .map(|(_, _, _, _, entry)| entry)
        .collect()
}

fn provenance_to_dto(registry: &ProvenanceRegistry) -> BTreeMap<String, ProvenanceRecordResponse> {
    registry
        .entries()
        .map(|(key, record)| (key.to_string(), provenance_record_to_dto(record)))
        .collect()
}

fn provenance_record_to_dto(record: &ProvenanceRecord) -> ProvenanceRecordResponse {
    let source_kind = match record.source.kind {
        DataSourceKind::InstitutionalDocument => "institutionalDocument",
        DataSourceKind::Observation => "observation",
        DataSourceKind::Inference => "inference",
        DataSourceKind::Assumption => "assumption",
    };
    let confidence = match record.confidence {
        ConfidenceLevel::Low => "low",
        ConfidenceLevel::Medium => "medium",
        ConfidenceLevel::High => "high",
    };

    ProvenanceRecordResponse {
        source: DataSourceResponse {
            kind: source_kind.to_string(),
            reference: record.source.reference.clone(),
        },
        confidence: confidence.to_string(),
        note: record.note.clone(),
    }
}

pub(super) fn projected_change_to_dto(change: &ProjectedChange) -> ProjectedChangeResponse {
    let action = match change.action {
        ChangeAction::Create => "create",
        ChangeAction::Update => "update",
        ChangeAction::Remove => "remove",
    };

    ProjectedChangeResponse {
        action: action.to_string(),
        entity: change.entity.to_string(),
        id: change.id.clone(),
        detail: change.detail.clone(),
    }
}

pub(super) fn preview_to_dto(preview: &GenerationPreview) -> GenerationPreviewResponse {
    GenerationPreviewResponse {
        changes: preview
            .changes
            .iter()
            .map(projected_change_to_dto)
            .collect(),
        warnings: preview.warnings.clone(),
    }
}

pub(super) fn import_issue_to_dto(issue: &ImportIssue) -> ImportIssueResponse {
    ImportIssueResponse {
        row: issue.row,
        column: issue.column.clone(),
        message: issue.message.clone(),
    }
}
