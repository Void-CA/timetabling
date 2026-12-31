use crate::temporal::WeekCalendar;

use super::model::{
    Area, CurriculumEntry, Demand, Group, Institution, Program, Space, Subject, Teacher,
    default_max_group_size, default_offer_term,
};
use super::validation::{ModelError, Validator};

/// Constructor paramétrico de una institución.
///
/// Acumula parámetros explícitos y valida la integridad del modelo al construir.
#[derive(Debug, Clone)]
pub struct InstitutionBuilder {
    calendar: WeekCalendar,
    offer_term: u32,
    max_group_size: u32,
    areas: Vec<Area>,
    subjects: Vec<Subject>,
    programs: Vec<Program>,
    curriculum: Vec<CurriculumEntry>,
    spaces: Vec<Space>,
    teachers: Vec<Teacher>,
    demands: Vec<Demand>,
    groups: Vec<Group>,
}

impl InstitutionBuilder {
    pub fn new(calendar: WeekCalendar) -> Self {
        Self {
            calendar,
            offer_term: default_offer_term(),
            max_group_size: default_max_group_size(),
            areas: Vec::new(),
            subjects: Vec::new(),
            programs: Vec::new(),
            curriculum: Vec::new(),
            spaces: Vec::new(),
            teachers: Vec::new(),
            demands: Vec::new(),
            groups: Vec::new(),
        }
    }

    pub fn offer_term(mut self, offer_term: u32) -> Self {
        self.offer_term = offer_term;
        self
    }

    pub fn max_group_size(mut self, max_group_size: u32) -> Self {
        self.max_group_size = max_group_size;
        self
    }

    pub fn area(mut self, area: Area) -> Self {
        self.areas.push(area);
        self
    }

    pub fn subject(mut self, subject: Subject) -> Self {
        self.subjects.push(subject);
        self
    }

    pub fn program(mut self, program: Program) -> Self {
        self.programs.push(program);
        self
    }

    pub fn curriculum_entry(mut self, entry: CurriculumEntry) -> Self {
        self.curriculum.push(entry);
        self
    }

    pub fn space(mut self, space: Space) -> Self {
        self.spaces.push(space);
        self
    }

    pub fn teacher(mut self, teacher: Teacher) -> Self {
        self.teachers.push(teacher);
        self
    }

    pub fn demand(mut self, demand: Demand) -> Self {
        self.demands.push(demand);
        self
    }

    pub fn group(mut self, group: Group) -> Self {
        self.groups.push(group);
        self
    }

    pub fn build(self) -> Result<Institution, Vec<ModelError>> {
        let institution = Institution {
            calendar: self.calendar,
            offer_term: self.offer_term,
            max_group_size: self.max_group_size,
            areas: self.areas,
            subjects: self.subjects,
            programs: self.programs,
            curriculum: self.curriculum,
            spaces: self.spaces,
            teachers: self.teachers,
            demands: self.demands,
            groups: self.groups,
        };

        let errors = Validator::validate_model(&institution);

        if errors.is_empty() {
            Ok(institution)
        } else {
            Err(errors)
        }
    }
}

impl Institution {
    pub fn builder(calendar: WeekCalendar) -> InstitutionBuilder {
        InstitutionBuilder::new(calendar)
    }
}
