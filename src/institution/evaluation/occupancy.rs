use crate::institution::model::Institution;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OccupancyStatus {
    Pending,
    Balanced,
    OverCapacity,
    UnderCapacity,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupOccupancy {
    pub group_id: String,
    pub subject_id: String,
    pub planned_students: u32,
    pub enrolled_students: Option<u32>,
    pub status: OccupancyStatus,
}

pub(super) fn group_occupancy(institution: &Institution) -> Vec<GroupOccupancy> {
    institution
        .groups
        .iter()
        .map(|group| {
            let status = match group.enrolled_students {
                None => OccupancyStatus::Pending,
                Some(enrolled) if enrolled > group.students => OccupancyStatus::OverCapacity,
                Some(enrolled)
                    if group.students > 0 && enrolled.saturating_mul(2) < group.students =>
                {
                    OccupancyStatus::UnderCapacity
                }
                Some(_) => OccupancyStatus::Balanced,
            };

            GroupOccupancy {
                group_id: group.id.clone(),
                subject_id: group.subject_id.clone(),
                planned_students: group.students,
                enrolled_students: group.enrolled_students,
                status,
            }
        })
        .collect()
}
