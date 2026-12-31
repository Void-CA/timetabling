use crate::api::error::ApiError;
use crate::institution::model::{Demand, Group};

use super::error::model_error_to_api;
use crate::api::workspace::dto::{DemandDto, GroupDto};

pub(crate) fn demand_from_dto(dto: DemandDto) -> Demand {
    Demand::new(dto.subject_id, dto.year, dto.shift, dto.students)
}

pub(crate) fn demand_to_dto(demand: &Demand) -> DemandDto {
    DemandDto {
        subject_id: demand.subject_id.clone(),
        year: demand.year,
        shift: demand.shift.clone(),
        students: demand.students,
    }
}

pub(crate) fn group_from_dto(dto: GroupDto) -> Result<Group, ApiError> {
    let mut built = Group::new(
        dto.id,
        dto.subject_id,
        dto.year,
        dto.shift,
        dto.students,
        dto.weekly_periods,
        dto.teacher_id,
        dto.required_kind,
    )
    .map_err(model_error_to_api)?;

    built.enrolled_students = dto.enrolled_students;

    if let Some(layout) = dto.session_layout_override {
        built = built.with_session_layout_override(layout);
    }

    if dto.allow_same_day_sessions {
        built = built.with_same_day_sessions(true);
    }

    if let Some(reason) = dto.exception_reason {
        built = built.with_exception_reason(reason);
    }

    Ok(built)
}

pub(crate) fn group_to_dto(group: &Group) -> GroupDto {
    GroupDto {
        id: group.id.clone(),
        subject_id: group.subject_id.clone(),
        year: group.year,
        shift: group.shift.clone(),
        students: group.students,
        weekly_periods: group.weekly_periods,
        teacher_id: group.teacher_id.clone(),
        required_kind: group.required_kind,
        enrolled_students: group.enrolled_students,
        session_layout_override: group.session_layout_override.clone(),
        allow_same_day_sessions: group.allow_same_day_sessions,
        exception_reason: group.exception_reason.clone(),
    }
}
