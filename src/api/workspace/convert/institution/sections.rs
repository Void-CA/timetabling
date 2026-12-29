use crate::api::error::ApiError;
use crate::institution::model::Section;

use super::error::model_error_to_api;
use crate::api::workspace::dto::SectionDto;

pub(crate) fn section_from_dto(dto: SectionDto) -> Result<Section, ApiError> {
    let mut built = Section::new(
        dto.id,
        dto.subject_id,
        dto.student_group_ids,
        dto.irregular_students,
        dto.weekly_periods,
        dto.teacher_id,
        dto.required_tags,
    )
    .map_err(model_error_to_api)?;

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

pub(crate) fn section_to_dto(section: &Section) -> SectionDto {
    SectionDto {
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
    }
}
