mod assignments;
mod distribution;
mod model;
mod overlaps;
mod report;
mod resolved;
mod resources;
mod span;
mod teachers;
mod unplaced;
mod violation;

pub use self::report::ValidationReport;
pub use self::violation::{AssignmentRef, OverlapKind, UnplacedSession, Violation};
pub use super::error::ModelError;

use crate::institution::model::Institution;
use crate::institution::plan::WeeklyPlan;

pub struct Validator;

impl Validator {
    pub fn model(institution: &Institution) -> Vec<ModelError> {
        model::validate_model(institution)
    }

    pub fn validate(institution: &Institution, plan: &WeeklyPlan) -> ValidationReport {
        let model_errors = model::validate_model(institution);

        if !model_errors.is_empty() {
            return ValidationReport {
                model_errors,
                violations: Vec::new(),
                unplaced: Vec::new(),
            };
        }

        let mut violations = Vec::new();
        let unplaced = unplaced::collect_unplaced(institution, plan, &mut violations);
        let resolved = assignments::validate_assignments(institution, plan, &mut violations);

        distribution::validate_same_day_distribution(&resolved, institution, &mut violations);
        overlaps::validate_overlaps(&resolved, &mut violations);
        teachers::validate_teacher_load_caps(&resolved, institution, &mut violations);

        ValidationReport {
            model_errors,
            violations,
            unplaced,
        }
    }
}
