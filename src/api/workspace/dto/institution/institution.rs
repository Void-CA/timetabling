use serde::{Deserialize, Serialize};

use super::{
    AreaDto, CalendarDto, CurriculumEntryDto, DemandDto, GroupDto, ProgramDto, SpaceDto,
    SubjectDto, TeacherDto,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstitutionDto {
    pub calendar: CalendarDto,
    #[serde(default = "default_offer_term")]
    pub offer_term: u32,
    #[serde(default = "default_max_group_size")]
    pub max_group_size: u32,
    #[serde(default)]
    pub areas: Vec<AreaDto>,
    #[serde(default)]
    pub subjects: Vec<SubjectDto>,
    #[serde(default)]
    pub programs: Vec<ProgramDto>,
    #[serde(default)]
    pub curriculum: Vec<CurriculumEntryDto>,
    #[serde(default)]
    pub spaces: Vec<SpaceDto>,
    #[serde(default)]
    pub teachers: Vec<TeacherDto>,
    #[serde(default)]
    pub demands: Vec<DemandDto>,
    #[serde(default)]
    pub groups: Vec<GroupDto>,
}

fn default_offer_term() -> u32 {
    1
}

fn default_max_group_size() -> u32 {
    30
}
