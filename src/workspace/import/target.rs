#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportTarget {
    Areas,
    Subjects,
    Spaces,
    Teachers,
    Demands,
}

impl ImportTarget {
    pub fn parse(value: &str) -> Result<Self, String> {
        match value.trim().to_ascii_lowercase().as_str() {
            "areas" => Ok(Self::Areas),
            "subjects" => Ok(Self::Subjects),
            "spaces" => Ok(Self::Spaces),
            "teachers" => Ok(Self::Teachers),
            "demands" => Ok(Self::Demands),
            other => Err(format!(
                "destino de importación inválido: '{other}' (usá areas, subjects, spaces, teachers o demands)"
            )),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Areas => "areas",
            Self::Subjects => "subjects",
            Self::Spaces => "spaces",
            Self::Teachers => "teachers",
            Self::Demands => "demands",
        }
    }

    pub(super) fn required_columns(self) -> &'static [&'static str] {
        match self {
            Self::Areas => &["id", "name"],
            Self::Subjects => &["id", "name", "area_id", "weekly_periods"],
            Self::Spaces => &["id", "name", "capacity", "kind"],
            Self::Teachers => &["id", "name", "areas", "max_weekly_periods"],
            Self::Demands => &["subject_id", "shift", "students"],
        }
    }
}
