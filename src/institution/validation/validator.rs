use crate::institution::error::ModelError;
use crate::institution::model::Institution;
use crate::institution::plan::WeeklyPlan;

use super::analysis::{PlanValidationAnalysis, analyze_plan_validation};
use super::model;
use super::report::ValidationReport;

pub struct Validator;

impl Validator {
    pub fn validate_model(institution: &Institution) -> Vec<ModelError> {
        model::validate_model(institution)
    }

    pub fn validate_plan(institution: &Institution, plan: &WeeklyPlan) -> ValidationReport {
        let PlanValidationAnalysis {
            model_errors,
            violations,
            unplaced,
            resolved_assignments: _,
        } = analyze_plan_validation(institution, plan);

        ValidationReport {
            model_errors,
            violations,
            unplaced,
        }
    }
}
