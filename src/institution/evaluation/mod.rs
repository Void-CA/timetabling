mod availability;
mod coverage;
mod report;
mod slots;
mod teacher_load;
mod utilization;

pub use self::availability::AvailabilityBoundSummary;
pub use self::coverage::{DemandSummary, SectionCoverage};
pub use self::report::EvaluationReport;
pub use self::teacher_load::{TeacherGroupPreference, TeacherLoad, TeacherLoadStatus};
pub use self::utilization::{SlotUsage, SpaceUtilization, TeacherUtilization};

use crate::institution::model::Institution;
use crate::institution::plan::WeeklyPlan;
use crate::institution::validation::{self, ValidationReport};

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

    let slots = slots::usable_academic_slots(institution);
    let teacher_loads = teacher_load::teacher_loads(institution, &resolved_assignments);
    let teacher_group_preferences =
        teacher_load::teacher_group_preferences(institution, &resolved_assignments);
    let space_utilization =
        utilization::space_utilization(institution, &resolved_assignments, &slots);
    let teacher_utilization =
        utilization::teacher_utilization(institution, &resolved_assignments, &slots);
    let slot_usage = utilization::slot_usage(&slots, &resolved_assignments);
    let coverage = coverage::section_coverage(institution, &resolved_assignments, &unplaced);
    let demand = coverage::demand_summary(&coverage);
    let availability_bounds = availability::availability_bounds(institution, &slots);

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

pub(super) fn ratio(used: u32, total: u32) -> f32 {
    if total == 0 {
        0.0
    } else {
        used as f32 / total as f32
    }
}
