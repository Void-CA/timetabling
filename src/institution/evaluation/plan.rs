use crate::institution::model::Institution;
use crate::institution::plan::WeeklyPlan;
use crate::institution::validation::{self, ValidationReport};

use super::AvailabilityBoundSummary;
use super::availability_bounds::availability_bounds;
use super::coverage::section_coverage;
use super::demand::{DemandSummary, demand_summary};
use super::report::EvaluationReport;
use super::slot_usage::slot_usage;
use super::slots::usable_academic_slots;
use super::space_utilization::space_utilization;
use super::teacher_group_preference::teacher_group_preferences;
use super::teacher_load::teacher_loads;
use super::teacher_utilization::teacher_utilization;

pub fn evaluate_plan(institution: &Institution, plan: &WeeklyPlan) -> EvaluationReport {
    let validation::PlanValidationAnalysis {
        model_errors,
        violations,
        unplaced,
        resolved_assignments,
    } = validation::analyze_plan_validation(institution, plan);

    let validation = ValidationReport {
        model_errors,
        violations,
        unplaced: unplaced.clone(),
    };

    if !validation.model_errors.is_empty() {
        return EvaluationReport {
            validation,
            teacher_loads: Vec::new(),
            teacher_group_preferences: Vec::new(),
            space_utilization: Vec::new(),
            teacher_utilization: Vec::new(),
            slot_usage: Vec::new(),
            coverage: Vec::new(),
            demand: DemandSummary::default(),
            availability_bounds: AvailabilityBoundSummary::default(),
        };
    }

    let slots = usable_academic_slots(institution);
    let teacher_loads = teacher_loads(institution, &resolved_assignments);
    let teacher_group_preferences = teacher_group_preferences(institution, &resolved_assignments);
    let space_utilization = space_utilization(institution, &resolved_assignments, &slots);
    let teacher_utilization = teacher_utilization(institution, &resolved_assignments, &slots);
    let slot_usage = slot_usage(&slots, &resolved_assignments);
    let coverage = section_coverage(institution, &resolved_assignments, &unplaced);
    let demand = demand_summary(&coverage);
    let availability_bounds = availability_bounds(institution, &slots);

    EvaluationReport {
        validation,
        teacher_loads,
        teacher_group_preferences,
        space_utilization,
        teacher_utilization,
        slot_usage,
        coverage,
        demand,
        availability_bounds,
    }
}
