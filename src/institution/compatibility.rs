use std::collections::BTreeMap;

use crate::institution::model::{Section, Space, StudentGroup, Subject, Teacher};

/// Predicados explícitos de compatibilidad entre recursos y actividades.
///
/// No incluyen disponibilidad temporal ni capacidad institucional global.
pub fn teacher_qualified_for_subject(teacher: &Teacher, subject: &Subject) -> bool {
    teacher.areas.contains(&subject.area_id)
}

pub fn missing_required_tags<'a>(section: &'a Section, space: &Space) -> Vec<&'a str> {
    section
        .required_tags
        .iter()
        .filter(|tag| !space.tags.contains(*tag))
        .map(String::as_str)
        .collect()
}

pub fn space_matches_required_tags(space: &Space, section: &Section) -> bool {
    missing_required_tags(section, space).is_empty()
}

pub fn section_enrollment(section: &Section, groups: &BTreeMap<&str, &StudentGroup>) -> u32 {
    section
        .student_group_ids
        .iter()
        .map(|group_id| groups.get(group_id.as_str()).map_or(0, |group| group.size))
        .sum::<u32>()
        + section.irregular_students
}

pub fn space_fits_enrollment(space: &Space, enrollment: u32) -> bool {
    space.capacity >= enrollment
}

pub fn space_compatible_with_section(space: &Space, section: &Section, enrollment: u32) -> bool {
    space_fits_enrollment(space, enrollment) && space_matches_required_tags(space, section)
}
