use crate::temporal::WeekCalendar;

use super::area::Area;
use super::cohort::Cohort;
use super::curriculum::CurriculumEntry;
use super::program::Program;
use super::section::Section;
use super::session_policy::SessionPolicy;
use super::space::Space;
use super::student_group::StudentGroup;
use super::study_plan::StudyPlan;
use super::subject::Subject;
use super::teacher::Teacher;
use super::teacher_load_policy::TeacherLoadPolicy;

/// Agregado raíz del modelo institucional.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Institution {
    pub calendar: WeekCalendar,
    #[serde(default)]
    pub areas: Vec<Area>,
    #[serde(default)]
    pub subjects: Vec<Subject>,
    #[serde(default)]
    pub programs: Vec<Program>,
    #[serde(default)]
    pub study_plans: Vec<StudyPlan>,
    #[serde(default)]
    pub curriculum: Vec<CurriculumEntry>,
    #[serde(default)]
    pub cohorts: Vec<Cohort>,
    #[serde(default)]
    pub student_groups: Vec<StudentGroup>,
    #[serde(default)]
    pub spaces: Vec<Space>,
    #[serde(default)]
    pub teachers: Vec<Teacher>,
    #[serde(default)]
    pub sections: Vec<Section>,
    #[serde(default)]
    pub session_policy: SessionPolicy,
    #[serde(default)]
    pub load_policy: TeacherLoadPolicy,
}

impl Institution {
    pub fn area(&self, id: &str) -> Option<&Area> {
        self.areas.iter().find(|area| area.id == id)
    }

    pub fn subject(&self, id: &str) -> Option<&Subject> {
        self.subjects.iter().find(|subject| subject.id == id)
    }

    pub fn program(&self, id: &str) -> Option<&Program> {
        self.programs.iter().find(|program| program.id == id)
    }

    pub fn study_plan(&self, id: &str) -> Option<&StudyPlan> {
        self.study_plans.iter().find(|plan| plan.id == id)
    }

    pub fn curriculum_entries(&self, study_plan_id: &str, level: u32) -> Vec<&CurriculumEntry> {
        self.curriculum
            .iter()
            .filter(|entry| entry.study_plan_id == study_plan_id && entry.level == level)
            .collect()
    }

    pub fn cohort(&self, id: &str) -> Option<&Cohort> {
        self.cohorts.iter().find(|cohort| cohort.id == id)
    }

    pub fn groups_for_cohort(&self, cohort_id: &str) -> Vec<&StudentGroup> {
        self.student_groups
            .iter()
            .filter(|group| group.cohort_id == cohort_id)
            .collect()
    }

    pub fn student_group(&self, id: &str) -> Option<&StudentGroup> {
        self.student_groups.iter().find(|group| group.id == id)
    }

    pub fn space(&self, id: &str) -> Option<&Space> {
        self.spaces.iter().find(|space| space.id == id)
    }

    pub fn teacher(&self, id: &str) -> Option<&Teacher> {
        self.teachers.iter().find(|teacher| teacher.id == id)
    }

    pub fn section(&self, id: &str) -> Option<&Section> {
        self.sections.iter().find(|section| section.id == id)
    }
}
