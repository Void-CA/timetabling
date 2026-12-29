use crate::institution::error::ModelError;

use super::super::violation::{UnplacedSession, Violation};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ValidationReport {
    pub model_errors: Vec<ModelError>,
    pub violations: Vec<Violation>,
    pub unplaced: Vec<UnplacedSession>,
}

impl ValidationReport {
    pub fn is_valid(&self) -> bool {
        self.model_errors.is_empty() && self.violations.is_empty() && self.unplaced.is_empty()
    }
}
