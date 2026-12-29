use crate::institution::evaluation::{
    AvailabilityBoundSummary, DemandSummary, EvaluationReport, SectionCoverage, SlotUsage,
    SpaceUtilization, TeacherGroupPreference, TeacherLoad, TeacherLoadStatus, TeacherUtilization,
};

use crate::api::workspace::dto::{
    AvailabilityBoundsResponse, DemandResponse, EvaluationResponse, SectionCoverageResponse,
    SlotUsageResponse, SpaceUtilizationResponse, TeacherGroupPreferenceResponse,
    TeacherLoadResponse, TeacherUtilizationResponse,
};

pub(crate) fn evaluation_to_dto(report: &EvaluationReport) -> EvaluationResponse {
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
