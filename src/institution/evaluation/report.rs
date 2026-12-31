use crate::institution::validation::ValidationReport;

use super::{
    AvailabilityBoundSummary, DemandSummary, GroupCoverage, GroupOccupancy, SlotUsage,
    SpaceUtilization, TeacherLoad, TeacherUtilization,
};

#[derive(Debug, Clone, PartialEq)]
pub struct EvaluationReport {
    pub validation: ValidationReport,
    pub teacher_loads: Vec<TeacherLoad>,
    pub space_utilization: Vec<SpaceUtilization>,
    pub teacher_utilization: Vec<TeacherUtilization>,
    pub slot_usage: Vec<SlotUsage>,
    pub coverage: Vec<GroupCoverage>,
    pub occupancy: Vec<GroupOccupancy>,
    pub demand: DemandSummary,
    pub availability_bounds: AvailabilityBoundSummary,
}

impl EvaluationReport {
    pub fn is_valid(&self) -> bool {
        self.validation.is_valid()
    }
}
