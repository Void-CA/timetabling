use crate::institution::model::Institution;

use super::academic::{
    area_to_dto, curriculum_to_dto, program_to_dto, study_plan_to_dto, subject_to_dto,
};
use super::calendar::calendar_to_dto;
use super::cohorts::{cohort_to_dto, student_group_to_dto};
use super::load_policy::load_policy_to_dto;
use super::resources::{space_to_dto, teacher_to_dto};
use super::sections::section_to_dto;
use super::session_policy::session_policy_to_dto;
use crate::api::workspace::dto::InstitutionDto;

pub(crate) fn institution_to_dto(institution: &Institution) -> InstitutionDto {
    InstitutionDto {
        calendar: calendar_to_dto(&institution.calendar),
        areas: institution.areas.iter().map(area_to_dto).collect(),
        subjects: institution.subjects.iter().map(subject_to_dto).collect(),
        programs: institution.programs.iter().map(program_to_dto).collect(),
        study_plans: institution
            .study_plans
            .iter()
            .map(study_plan_to_dto)
            .collect(),
        curriculum: institution
            .curriculum
            .iter()
            .map(curriculum_to_dto)
            .collect(),
        cohorts: institution.cohorts.iter().map(cohort_to_dto).collect(),
        student_groups: institution
            .student_groups
            .iter()
            .map(student_group_to_dto)
            .collect(),
        spaces: institution.spaces.iter().map(space_to_dto).collect(),
        teachers: institution.teachers.iter().map(teacher_to_dto).collect(),
        sections: institution.sections.iter().map(section_to_dto).collect(),
        session_policy: session_policy_to_dto(&institution.session_policy),
        load_policy: load_policy_to_dto(&institution.load_policy),
    }
}
