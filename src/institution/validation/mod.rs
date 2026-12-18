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
pub(crate) use self::resolved::ResolvedAssignment;
pub(crate) use self::span::resolve_session_span_bounds;
pub use self::violation::{AssignmentRef, OverlapKind, UnplacedSession, Violation};
pub use super::error::ModelError;

use crate::institution::model::Institution;
use crate::institution::plan::WeeklyPlan;

#[derive(Debug)]
pub(crate) struct PlanValidationAnalysis {
    pub(crate) model_errors: Vec<ModelError>,
    pub(crate) violations: Vec<Violation>,
    pub(crate) unplaced: Vec<UnplacedSession>,
    pub(crate) resolved_assignments: Vec<ResolvedAssignment>,
}

pub(crate) fn analyze_plan_validation(
    institution: &Institution,
    plan: &WeeklyPlan,
) -> PlanValidationAnalysis {
    let model_errors = model::validate_model(institution);

    if !model_errors.is_empty() {
        return PlanValidationAnalysis {
            model_errors,
            violations: Vec::new(),
            unplaced: Vec::new(),
            resolved_assignments: Vec::new(),
        };
    }

    let mut violations = Vec::new();
    let unplaced = unplaced::collect_unplaced(institution, plan, &mut violations);
    let resolved_assignments =
        assignments::validate_assignments(institution, plan, &mut violations);

    distribution::validate_same_day_distribution(
        &resolved_assignments,
        institution,
        &mut violations,
    );
    overlaps::validate_overlaps(&resolved_assignments, &mut violations);
    teachers::validate_teacher_load_caps(&resolved_assignments, institution, &mut violations);

    PlanValidationAnalysis {
        model_errors,
        violations,
        unplaced,
        resolved_assignments,
    }
}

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
