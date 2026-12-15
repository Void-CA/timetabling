mod capacity;
mod coverage;
mod report;
mod slots;
mod teacher_load;
mod utilization;

pub use self::capacity::CapacitySummary;
pub use self::coverage::{DemandSummary, SectionCoverage};
pub use self::report::EvaluationReport;
pub use self::teacher_load::{TeacherGroupPreference, TeacherLoad, TeacherLoadStatus};
pub use self::utilization::{SlotUsage, SpaceUtilization, TeacherUtilization};

use crate::institution::model::Institution;
use crate::institution::plan::WeeklyPlan;
use crate::institution::validation::{self, ValidationReport};

pub fn evaluate(institution: &Institution, plan: &WeeklyPlan) -> EvaluationReport {
    let validation::Analysis {
        model_errors,
        violations,
        unplaced,
        resolved,
    } = validation::analyze(institution, plan);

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
            capacity: CapacitySummary::default(),
        };
    }

    let slots = slots::usable_academic_slots(institution);
    let teacher_loads = teacher_load::teacher_loads(institution, &resolved);
    let teacher_group_preferences = teacher_load::teacher_group_preferences(institution, &resolved);
    let space_utilization = utilization::space_utilization(institution, &resolved, &slots);
    let teacher_utilization = utilization::teacher_utilization(institution, &resolved, &slots);
    let slot_usage = utilization::slot_usage(&slots, &resolved);
    let coverage = coverage::section_coverage(institution, &resolved, &unplaced);
    let demand = coverage::demand_summary(&coverage);
    let capacity = capacity::capacity_summary(
        institution,
        &slots,
        demand.required_periods,
        demand.scheduled_periods,
    );

    EvaluationReport {
        validation,
        teacher_loads,
        teacher_group_preferences,
        space_utilization,
        teacher_utilization,
        slot_usage,
        coverage,
        demand,
        capacity,
    }
}

pub(super) fn ratio(used: u32, total: u32) -> f32 {
    if total == 0 {
        0.0
    } else {
        used as f32 / total as f32
    }
}
