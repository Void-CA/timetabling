use crate::temporal::WeekCalendar;

use super::model::{
    Area, Cohort, CurriculumEntry, Institution, Program, Section, SessionPolicy, Space,
    StudentGroup, StudyPlan, Subject, Teacher, TeacherLoadPolicy,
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
    programs: Vec<Program>,
    study_plans: Vec<StudyPlan>,
    curriculum: Vec<CurriculumEntry>,
    cohorts: Vec<Cohort>,
    student_groups: Vec<StudentGroup>,
    spaces: Vec<Space>,
    teachers: Vec<Teacher>,
    sections: Vec<Section>,
    session_policy: SessionPolicy,
    load_policy: TeacherLoadPolicy,
}

impl InstitutionBuilder {
    pub fn new(calendar: WeekCalendar) -> Self {
        Self {
            calendar,
            areas: Vec::new(),
            subjects: Vec::new(),
            programs: Vec::new(),
            study_plans: Vec::new(),
            curriculum: Vec::new(),
            cohorts: Vec::new(),
            student_groups: Vec::new(),
            spaces: Vec::new(),
            teachers: Vec::new(),
            sections: Vec::new(),
            session_policy: SessionPolicy::default(),
            load_policy: TeacherLoadPolicy::default(),
        }
    }

    pub fn session_policy(mut self, policy: SessionPolicy) -> Self {
        self.session_policy = policy;
        self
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

    pub fn program(mut self, program: Program) -> Self {
        self.programs.push(program);
        self
    }

    pub fn study_plan(mut self, study_plan: StudyPlan) -> Self {
        self.study_plans.push(study_plan);
        self
    }

    pub fn curriculum_entry(mut self, entry: CurriculumEntry) -> Self {
        self.curriculum.push(entry);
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
            programs: self.programs,
            study_plans: self.study_plans,
            curriculum: self.curriculum,
            cohorts: self.cohorts,
            student_groups: self.student_groups,
            spaces: self.spaces,
            teachers: self.teachers,
            sections: self.sections,
            session_policy: self.session_policy,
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
