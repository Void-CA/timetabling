use crate::api::workspace::dto::CurriculumEntryDto;
use crate::institution::model::CurriculumEntry;

pub(crate) fn curriculum_entry_from_dto(dto: CurriculumEntryDto) -> CurriculumEntry {
    CurriculumEntry::new(
        dto.program_id,
        dto.subject_id,
        dto.year,
        dto.term,
        dto.prerequisites,
    )
}

pub(crate) fn curriculum_entry_to_dto(entry: &CurriculumEntry) -> CurriculumEntryDto {
    CurriculumEntryDto {
        program_id: entry.program_id.clone(),
        subject_id: entry.subject_id.clone(),
        year: entry.year,
        term: entry.term,
        prerequisites: entry.prerequisites.clone(),
    }
}
