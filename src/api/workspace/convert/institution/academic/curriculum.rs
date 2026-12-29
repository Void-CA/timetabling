use crate::institution::model::CurriculumEntry;

use crate::api::workspace::dto::CurriculumEntryDto;

pub(crate) fn curriculum_from_dto(dto: CurriculumEntryDto) -> CurriculumEntry {
    CurriculumEntry::new(
        dto.study_plan_id,
        dto.level,
        dto.subject_id,
        dto.weekly_periods,
        dto.required_tags,
        dto.split_by_group,
    )
}

pub(crate) fn curriculum_to_dto(entry: &CurriculumEntry) -> CurriculumEntryDto {
    CurriculumEntryDto {
        study_plan_id: entry.study_plan_id.clone(),
        level: entry.level,
        subject_id: entry.subject_id.clone(),
        weekly_periods: entry.weekly_periods,
        required_tags: entry.required_tags.iter().cloned().collect(),
        split_by_group: entry.split_by_group,
    }
}
