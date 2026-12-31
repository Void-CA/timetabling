use crate::institution::model::Institution;

use super::academic::{area_to_dto, curriculum_entry_to_dto, program_to_dto, subject_to_dto};
use super::calendar::calendar_to_dto;
use super::demands::{demand_to_dto, group_to_dto};
use super::resources::{space_to_dto, teacher_to_dto};
use crate::api::workspace::dto::InstitutionDto;

pub(crate) fn institution_to_dto(institution: &Institution) -> InstitutionDto {
    InstitutionDto {
        calendar: calendar_to_dto(&institution.calendar),
        offer_term: institution.offer_term,
        max_group_size: institution.max_group_size,
        areas: institution.areas.iter().map(area_to_dto).collect(),
        subjects: institution.subjects.iter().map(subject_to_dto).collect(),
        programs: institution.programs.iter().map(program_to_dto).collect(),
        curriculum: institution
            .curriculum
            .iter()
            .map(curriculum_entry_to_dto)
            .collect(),
        spaces: institution.spaces.iter().map(space_to_dto).collect(),
        teachers: institution.teachers.iter().map(teacher_to_dto).collect(),
        demands: institution.demands.iter().map(demand_to_dto).collect(),
        groups: institution.groups.iter().map(group_to_dto).collect(),
    }
}
