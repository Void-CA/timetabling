use crate::api::workspace::dto::CurriculumEntryDto;
use crate::institution::model::CurriculumEntry;

pub(crate) fn curriculum_entry_from_dto(dto: CurriculumEntryDto) -> CurriculumEntry {
    CurriculumEntry::new(
        dto.program_id,
        dto.subject_id,
        dto.level,
        dto.prerequisites,
    )
}

pub(crate) fn curriculum_entry_to_dto(entry: &CurriculumEntry) -> CurriculumEntryDto {
    CurriculumEntryDto {
        program_id: entry.program_id.clone(),
        subject_id: entry.subject_id.clone(),
        level: entry.level,
        prerequisites: entry.prerequisites.clone(),
    }
}
