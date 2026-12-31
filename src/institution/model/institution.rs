use crate::temporal::WeekCalendar;

use super::area::Area;
use super::curriculum_entry::CurriculumEntry;
use super::demand::Demand;
use super::group::Group;
use super::program::Program;
use super::session_policy::SessionPolicy;
use super::space::Space;
use super::subject::Subject;
use super::teacher::Teacher;

pub fn default_max_group_size() -> u32 {
    30
}

pub fn default_offer_term() -> u32 {
    1
}

/// Agregado raíz del modelo institucional de ULSA.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Institution {
    pub calendar: WeekCalendar,
    #[serde(default = "default_offer_term")]
    pub offer_term: u32,
    #[serde(default = "default_max_group_size")]
    pub max_group_size: u32,
    #[serde(default)]
    pub areas: Vec<Area>,
    #[serde(default)]
    pub subjects: Vec<Subject>,
    #[serde(default)]
    pub programs: Vec<Program>,
    #[serde(default)]
    pub curriculum: Vec<CurriculumEntry>,
    #[serde(default)]
    pub spaces: Vec<Space>,
    #[serde(default)]
    pub teachers: Vec<Teacher>,
    #[serde(default)]
    pub demands: Vec<Demand>,
    #[serde(default)]
    pub groups: Vec<Group>,
}

impl Institution {
    /// Perfil ULSA fijo de reglas de sesión.
    pub fn session_policy(&self) -> SessionPolicy {
        SessionPolicy
    }

    pub fn area(&self, id: &str) -> Option<&Area> {
        self.areas.iter().find(|area| area.id == id)
    }

    pub fn subject(&self, id: &str) -> Option<&Subject> {
        self.subjects.iter().find(|subject| subject.id == id)
    }

    pub fn program(&self, id: &str) -> Option<&Program> {
        self.programs.iter().find(|program| program.id == id)
    }

    pub fn curriculum_entry(&self, program_id: &str, subject_id: &str) -> Option<&CurriculumEntry> {
        self.curriculum
            .iter()
            .find(|entry| entry.program_id == program_id && entry.subject_id == subject_id)
    }

    pub fn space(&self, id: &str) -> Option<&Space> {
        self.spaces.iter().find(|space| space.id == id)
    }

    pub fn teacher(&self, id: &str) -> Option<&Teacher> {
        self.teachers.iter().find(|teacher| teacher.id == id)
    }

    pub fn group(&self, id: &str) -> Option<&Group> {
        self.groups.iter().find(|group| group.id == id)
    }

    pub fn demand(&self, subject_id: &str, year: u32, shift: &str) -> Option<&Demand> {
        self.demands.iter().find(|demand| {
            demand.subject_id == subject_id && demand.year == year && demand.shift == shift
        })
    }

    /// Entradas de la malla activas para el cuatrimestre de la oferta actual.
    pub fn active_curriculum_entries(&self) -> Vec<&CurriculumEntry> {
        self.curriculum
            .iter()
            .filter(|entry| entry.term == self.offer_term)
            .collect()
    }

    /// Carreras en las que se dicta una materia en el año y cuatrimestre de la oferta.
    pub fn programs_for(&self, subject_id: &str, year: u32) -> Vec<&Program> {
        let program_ids: std::collections::BTreeSet<&str> = self
            .curriculum
            .iter()
            .filter(|entry| {
                entry.subject_id == subject_id
                    && entry.year == year
                    && entry.term == self.offer_term
            })
            .map(|entry| entry.program_id.as_str())
            .collect();
        self.programs
            .iter()
            .filter(|program| program_ids.contains(program.id.as_str()))
            .collect()
    }
}
