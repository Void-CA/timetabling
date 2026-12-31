mod availability_bounds;
mod coverage;
mod demand;
mod occupancy;
mod plan;
mod ratio;
mod report;
mod slot_usage;
mod slots;
mod space_utilization;
mod teacher_load;
mod teacher_utilization;

pub use self::availability_bounds::AvailabilityBoundSummary;
pub use self::coverage::GroupCoverage;
pub use self::demand::DemandSummary;
pub use self::occupancy::{GroupOccupancy, OccupancyStatus};
pub use self::plan::evaluate_plan;
pub use self::report::EvaluationReport;
pub use self::slot_usage::SlotUsage;
pub use self::space_utilization::SpaceUtilization;
pub use self::teacher_load::{
    ALERT_AFTER_WEEKLY_PERIODS, RECOMMENDED_WEEKLY_PERIODS, TeacherLoad, TeacherLoadStatus,
};
pub use self::teacher_utilization::TeacherUtilization;
