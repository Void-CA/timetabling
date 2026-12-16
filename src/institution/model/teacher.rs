use std::collections::BTreeSet;

use crate::institution::error::ModelError;

use super::availability::AvailabilityWindow;
use super::{non_empty_id, non_empty_name};

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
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

/// Política blanda de carga docente semanal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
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
