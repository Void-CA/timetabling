use crate::temporal::WeekCalendar;

use super::area::Area;
use super::cohort::Cohort;
use super::section::Section;
use super::space::Space;
use super::student_group::StudentGroup;
use super::subject::Subject;
use super::teacher::{Teacher, TeacherLoadPolicy};

/// Agregado raíz del modelo institucional.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Institution {
    pub calendar: WeekCalendar,
    pub areas: Vec<Area>,
    pub subjects: Vec<Subject>,
    pub cohorts: Vec<Cohort>,
    pub student_groups: Vec<StudentGroup>,
    pub spaces: Vec<Space>,
    pub teachers: Vec<Teacher>,
    pub sections: Vec<Section>,
    pub load_policy: TeacherLoadPolicy,
}

impl Institution {
    pub fn area(&self, id: &str) -> Option<&Area> {
        self.areas.iter().find(|area| area.id == id)
    }

    pub fn subject(&self, id: &str) -> Option<&Subject> {
        self.subjects.iter().find(|subject| subject.id == id)
    }

    pub fn cohort(&self, id: &str) -> Option<&Cohort> {
        self.cohorts.iter().find(|cohort| cohort.id == id)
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
