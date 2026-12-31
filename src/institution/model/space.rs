use crate::institution::error::ModelError;

use super::availability::AvailabilityWindow;
use super::identity::{non_empty_id, non_empty_name};
use super::space_kind::SpaceKind;

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Space {
    pub id: String,
    pub name: String,
    pub capacity: u32,
    pub kind: SpaceKind,
    pub availability: Option<Vec<AvailabilityWindow>>,
}

impl Space {
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        capacity: u32,
        kind: SpaceKind,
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
            kind,
            availability,
        })
    }
}
