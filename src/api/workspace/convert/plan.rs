use crate::api::common::{parse_time, parse_weekday};
use crate::api::error::ApiError;
use crate::institution::plan::{SessionAssignment, WeeklyPlan};

use crate::api::workspace::dto::{SessionAssignmentDto, WeeklyPlanDto};

pub(crate) fn plan_from_dto(dto: WeeklyPlanDto) -> Result<WeeklyPlan, ApiError> {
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

pub(crate) fn plan_to_dto(plan: &WeeklyPlan) -> WeeklyPlanDto {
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
