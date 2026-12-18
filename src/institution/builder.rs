use crate::temporal::WeekCalendar;

use super::model::{
    Area, Cohort, Institution, Section, Space, StudentGroup, Subject, Teacher, TeacherLoadPolicy,
};
use super::validation::{ModelError, Validator};

/// Constructor paramétrico de una institución.
///
/// Acumula parámetros explícitos y valida la integridad del modelo al construir.
#[derive(Debug, Clone)]
pub struct InstitutionBuilder {
    calendar: WeekCalendar,
    areas: Vec<Area>,
    subjects: Vec<Subject>,
    cohorts: Vec<Cohort>,
    student_groups: Vec<StudentGroup>,
    spaces: Vec<Space>,
    teachers: Vec<Teacher>,
    sections: Vec<Section>,
    load_policy: TeacherLoadPolicy,
}

impl InstitutionBuilder {
    pub fn new(calendar: WeekCalendar) -> Self {
        Self {
            calendar,
            areas: Vec::new(),
            subjects: Vec::new(),
            cohorts: Vec::new(),
            student_groups: Vec::new(),
            spaces: Vec::new(),
            teachers: Vec::new(),
            sections: Vec::new(),
            load_policy: TeacherLoadPolicy::default(),
        }
    }

    pub fn load_policy(mut self, policy: TeacherLoadPolicy) -> Self {
        self.load_policy = policy;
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

    pub fn cohort(mut self, cohort: Cohort) -> Self {
        self.cohorts.push(cohort);
        self
    }

    pub fn student_group(mut self, student_group: StudentGroup) -> Self {
        self.student_groups.push(student_group);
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

    pub fn section(mut self, section: Section) -> Self {
        self.sections.push(section);
        self
    }

    pub fn build(self) -> Result<Institution, Vec<ModelError>> {
        let institution = Institution {
            calendar: self.calendar,
            areas: self.areas,
            subjects: self.subjects,
            cohorts: self.cohorts,
            student_groups: self.student_groups,
            spaces: self.spaces,
            teachers: self.teachers,
            sections: self.sections,
            load_policy: self.load_policy,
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
