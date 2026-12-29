use crate::institution::error::ModelError;
use crate::institution::model::Institution;
use crate::institution::plan::WeeklyPlan;

use super::assignments;
use super::distribution;
use super::model;
use super::overlaps;
use super::resolved::ResolvedAssignment;
use super::teachers;
use super::unplaced;
use super::violation::{UnplacedSession, Violation};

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
