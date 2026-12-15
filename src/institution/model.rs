use std::collections::BTreeSet;

use crate::temporal::{DTime, WeekCalendar, Weekday};

use super::validation::ModelError;

fn non_empty_id(entity: &'static str, id: impl Into<String>) -> Result<String, ModelError> {
    let id = id.into();

    if id.trim().is_empty() {
        return Err(ModelError::EmptyId { entity });
    }

    Ok(id)
}

fn non_empty_name(
    entity: &'static str,
    id: &str,
    name: impl Into<String>,
) -> Result<String, ModelError> {
    let name = name.into();

    if name.trim().is_empty() {
        return Err(ModelError::EmptyName {
            entity,
            id: id.to_string(),
        });
    }

    Ok(name)
}

/// Área de conocimiento. Las materias se agrupan bajo un área principal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Area {
    pub id: String,
    pub name: String,
}

impl Area {
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Result<Self, ModelError> {
        let id = non_empty_id("area", id)?;
        let name = non_empty_name("area", &id, name)?;

        Ok(Self { id, name })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Subject {
    pub id: String,
    pub name: String,
    pub area_id: String,
}

impl Subject {
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        area_id: impl Into<String>,
    ) -> Result<Self, ModelError> {
        let id = non_empty_id("subject", id)?;
        let name = non_empty_name("subject", &id, name)?;

        Ok(Self {
            id,
            name,
            area_id: area_id.into(),
        })
    }
}

/// Etiqueta organizativa (carrera/año).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cohort {
    pub id: String,
    pub name: String,
}

impl Cohort {
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Result<Self, ModelError> {
        let id = non_empty_id("cohort", id)?;
        let name = non_empty_name("cohort", &id, name)?;

        Ok(Self { id, name })
    }
}

/// Conjunto atómico de estudiantes; unidad de conflicto de solape.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StudentGroup {
    pub id: String,
    pub cohort_id: String,
    pub size: u32,
}

impl StudentGroup {
    pub fn new(
        id: impl Into<String>,
        cohort_id: impl Into<String>,
        size: u32,
    ) -> Result<Self, ModelError> {
        let id = non_empty_id("student_group", id)?;

        if size == 0 {
            return Err(ModelError::ZeroGroupSize { group_id: id });
        }

        Ok(Self {
            id,
            cohort_id: cohort_id.into(),
            size,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AvailabilityWindow {
    pub weekday: Weekday,
    pub start: DTime,
    pub end: DTime,
}

impl AvailabilityWindow {
    pub fn new(weekday: Weekday, start: DTime, end: DTime) -> Result<Self, ModelError> {
        if start >= end {
            return Err(ModelError::InvalidAvailabilityWindow {
                resource: "availability",
                id: String::new(),
                weekday,
                start,
                end,
            });
        }

        Ok(Self {
            weekday,
            start,
            end,
        })
    }

    pub fn contains(&self, weekday: Weekday, start: DTime, end: DTime) -> bool {
        self.weekday == weekday && self.start <= start && end <= self.end
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Space {
    pub id: String,
    pub name: String,
    pub capacity: u32,
    pub tags: BTreeSet<String>,
    pub availability: Option<Vec<AvailabilityWindow>>,
}

impl Space {
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        capacity: u32,
        tags: impl IntoIterator<Item = impl Into<String>>,
        availability: Option<Vec<AvailabilityWindow>>,
    ) -> Result<Self, ModelError> {
        let id = non_empty_id("space", id)?;
        let name = non_empty_name("space", &id, name)?;

        if capacity == 0 {
            return Err(ModelError::ZeroSpaceCapacity { space_id: id });
        }

        Ok(Self {
            id,
            name,
            capacity,
            tags: tags.into_iter().map(Into::into).collect(),
            availability,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Teacher {
    pub id: String,
    pub name: String,
    pub areas: BTreeSet<String>,
    pub availability: Option<Vec<AvailabilityWindow>>,
    pub max_weekly_periods: Option<u32>,
}

impl Teacher {
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        areas: impl IntoIterator<Item = impl Into<String>>,
        availability: Option<Vec<AvailabilityWindow>>,
        max_weekly_periods: Option<u32>,
    ) -> Result<Self, ModelError> {
        let id = non_empty_id("teacher", id)?;
        let name = non_empty_name("teacher", &id, name)?;

        Ok(Self {
            id,
            name,
            areas: areas.into_iter().map(Into::into).collect(),
            availability,
            max_weekly_periods,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    pub id: String,
    pub subject_id: String,
    pub student_group_ids: Vec<String>,
    pub irregular_students: u32,
    pub weekly_periods: u32,
    pub teacher_id: Option<String>,
    pub required_tags: BTreeSet<String>,
    /// Excepción explícita al patrón institucional de sesiones.
    pub session_layout_override: Option<Vec<u32>>,
    /// Excepción explícita a la regla de días distintos para cargas > 3.
    pub allow_same_day_sessions: bool,
    pub exception_reason: Option<String>,
}

impl Section {
    pub fn new(
        id: impl Into<String>,
        subject_id: impl Into<String>,
        student_group_ids: Vec<String>,
        irregular_students: u32,
        weekly_periods: u32,
        teacher_id: Option<String>,
        required_tags: impl IntoIterator<Item = impl Into<String>>,
    ) -> Result<Self, ModelError> {
        let id = non_empty_id("section", id)?;
        let subject_id = subject_id.into();

        if session_layout(weekly_periods).is_none() {
            return Err(ModelError::UnsupportedWeeklyPeriods {
                section_id: id,
                weekly_periods,
            });
        }

        if student_group_ids.is_empty() && irregular_students == 0 {
            return Err(ModelError::EmptySectionEnrollment { section_id: id });
        }

        Ok(Self {
            id,
            subject_id,
            student_group_ids,
            irregular_students,
            weekly_periods,
            teacher_id,
            required_tags: required_tags.into_iter().map(Into::into).collect(),
            session_layout_override: None,
            allow_same_day_sessions: false,
            exception_reason: None,
        })
    }

    pub fn with_session_layout_override(mut self, layout: Vec<u32>) -> Self {
        self.session_layout_override = Some(layout);
        self
    }

    pub fn with_same_day_sessions(mut self, allowed: bool) -> Self {
        self.allow_same_day_sessions = allowed;
        self
    }

    pub fn with_exception_reason(mut self, reason: impl Into<String>) -> Self {
        self.exception_reason = Some(reason.into());
        self
    }

    /// Cantidad de períodos de cada sesión semanal.
    ///
    /// Usa el override de la sección si existe; si el override no es válido,
    /// devuelve `None` para que el validador lo reporte.
    pub fn session_layout(&self) -> Option<Vec<u32>> {
        match &self.session_layout_override {
            Some(layout) => {
                if valid_session_layout_override(self.weekly_periods, layout) {
                    Some(layout.clone())
                } else {
                    None
                }
            }
            None => session_layout(self.weekly_periods).map(|items| items.to_vec()),
        }
    }
}

/// Patrón institucional de descomposición de la carga semanal en sesiones.
///
/// La carga de 7 períodos observada en el as-is es una anomalía y queda fuera.
pub fn session_layout(weekly_periods: u32) -> Option<&'static [u32]> {
    match weekly_periods {
        1 => Some(&[1]),
        2 => Some(&[2]),
        3 => Some(&[3]),
        4 => Some(&[2, 2]),
        5 => Some(&[3, 2]),
        6 => Some(&[2, 2, 2]),
        _ => None,
    }
}

/// Valida un override de layout de sesiones para una carga semanal dada.
pub fn valid_session_layout_override(weekly_periods: u32, layout: &[u32]) -> bool {
    session_layout(weekly_periods).is_some()
        && !layout.is_empty()
        && layout.iter().all(|periods| (1..=3).contains(periods))
        && layout.iter().copied().sum::<u32>() == weekly_periods
}

/// Política blanda de carga docente semanal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TeacherLoadPolicy {
    pub recommended_weekly_periods: u32,
    pub alert_after_weekly_periods: u32,
}

impl Default for TeacherLoadPolicy {
    fn default() -> Self {
        Self {
            recommended_weekly_periods: 20,
            alert_after_weekly_periods: 30,
        }
    }
}

/// Agregado raíz del modelo institucional.
#[derive(Debug, Clone, PartialEq, Eq)]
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
