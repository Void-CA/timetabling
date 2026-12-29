use serde::{Deserialize, Serialize};

use super::{
    AreaDto, CalendarDto, CohortDto, CurriculumEntryDto, ProgramDto, SectionDto, SessionPolicyDto,
    SpaceDto, StudentGroupDto, StudyPlanDto, SubjectDto, TeacherDto, TeacherLoadPolicyDto,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstitutionDto {
    pub calendar: CalendarDto,
    #[serde(default)]
    pub areas: Vec<AreaDto>,
    #[serde(default)]
    pub subjects: Vec<SubjectDto>,
    #[serde(default)]
    pub programs: Vec<ProgramDto>,
    #[serde(default)]
    pub study_plans: Vec<StudyPlanDto>,
    #[serde(default)]
    pub curriculum: Vec<CurriculumEntryDto>,
    #[serde(default)]
    pub cohorts: Vec<CohortDto>,
    #[serde(default)]
    pub student_groups: Vec<StudentGroupDto>,
    #[serde(default)]
    pub spaces: Vec<SpaceDto>,
    #[serde(default)]
    pub teachers: Vec<TeacherDto>,
    #[serde(default)]
    pub sections: Vec<SectionDto>,
    #[serde(default)]
    pub session_policy: SessionPolicyDto,
    #[serde(default)]
    pub load_policy: TeacherLoadPolicyDto,
}
