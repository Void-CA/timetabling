#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportTarget {
    Areas,
    Subjects,
    Programs,
    Curriculum,
    Spaces,
    Teachers,
    Demands,
    Enrollments,
    Availability,
}

impl ImportTarget {
    pub fn parse(value: &str) -> Result<Self, String> {
        match value.trim().to_ascii_lowercase().as_str() {
            "areas" => Ok(Self::Areas),
            "subjects" => Ok(Self::Subjects),
            "programs" | "programas" => Ok(Self::Programs),
            "curriculum" | "malla" => Ok(Self::Curriculum),
            "spaces" => Ok(Self::Spaces),
            "teachers" => Ok(Self::Teachers),
            "demands" => Ok(Self::Demands),
            "enrollments" | "inscripciones" => Ok(Self::Enrollments),
            "availability" | "disponibilidad" => Ok(Self::Availability),
            other => Err(format!(
                "destino de importación inválido: '{other}' (usá areas, subjects, programs, curriculum, spaces, teachers, demands, enrollments o availability)"
            )),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Areas => "areas",
            Self::Subjects => "subjects",
            Self::Programs => "programs",
            Self::Curriculum => "curriculum",
            Self::Spaces => "spaces",
            Self::Teachers => "teachers",
            Self::Demands => "demands",
            Self::Enrollments => "enrollments",
            Self::Availability => "availability",
        }
    }

    pub(super) fn required_columns(self) -> &'static [&'static str] {
        match self {
            Self::Areas => &["id", "name"],
            Self::Subjects => &["id", "name", "area_id", "weekly_periods"],
            Self::Programs => &["id", "name", "plan_name", "term_label", "term_count"],
            Self::Curriculum => &["program_id", "subject_id", "level"],
            Self::Spaces => &["id", "name", "capacity", "kind"],
            Self::Teachers => &["id", "name", "areas", "max_weekly_periods"],
            Self::Demands => &["subject_id", "shift", "students"],
            Self::Enrollments => &["group_id", "enrolled_students"],
            Self::Availability => &["resource_type", "code", "windows"],
        }
    }
}
