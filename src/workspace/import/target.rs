#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportTarget {
    Areas,
    Subjects,
    Spaces,
    Teachers,
    Programs,
    StudyPlans,
    Curriculum,
    Cohorts,
}

impl ImportTarget {
    pub fn parse(value: &str) -> Result<Self, String> {
        match value.trim().to_ascii_lowercase().as_str() {
            "areas" => Ok(Self::Areas),
            "subjects" => Ok(Self::Subjects),
            "spaces" => Ok(Self::Spaces),
            "teachers" => Ok(Self::Teachers),
            "programs" => Ok(Self::Programs),
            "study_plans" | "studyplans" | "plans" => Ok(Self::StudyPlans),
            "curriculum" => Ok(Self::Curriculum),
            "cohorts" => Ok(Self::Cohorts),
            other => Err(format!(
                "destino de importación inválido: '{other}' (usá areas, subjects, spaces, teachers, programs, study_plans, curriculum o cohorts)"
            )),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Areas => "areas",
            Self::Subjects => "subjects",
            Self::Spaces => "spaces",
            Self::Teachers => "teachers",
            Self::Programs => "programs",
            Self::StudyPlans => "study_plans",
            Self::Curriculum => "curriculum",
            Self::Cohorts => "cohorts",
        }
    }

    pub(super) fn required_columns(self) -> &'static [&'static str] {
        match self {
            Self::Areas => &["id", "name"],
            Self::Subjects => &["id", "name", "area_id"],
            Self::Spaces => &["id", "name", "capacity", "tags"],
            Self::Teachers => &["id", "name", "areas", "max_weekly_periods"],
            Self::Programs => &["id", "name"],
            Self::StudyPlans => &["id", "program_id", "name", "levels"],
            Self::Curriculum => &[
                "study_plan_id",
                "level",
                "subject_id",
                "weekly_periods",
                "required_tags",
                "split_by_group",
            ],
            Self::Cohorts => &["id", "name", "study_plan_id", "level", "students"],
        }
    }
}
