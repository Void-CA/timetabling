use crate::institution::model::{Group, Space, Subject, Teacher};

/// Predicados explícitos de compatibilidad entre recursos y actividades.
///
/// No incluyen disponibilidad temporal ni capacidad institucional global.
pub fn teacher_qualified_for_subject(teacher: &Teacher, subject: &Subject) -> bool {
    teacher.areas.contains(&subject.area_id)
}

pub fn missing_required_tags<'a>(group: &'a Group, space: &Space) -> Vec<&'a str> {
    group
        .required_tags
        .iter()
        .filter(|tag| !space.tags.contains(*tag))
        .map(String::as_str)
        .collect()
}

pub fn space_matches_required_tags(space: &Space, group: &Group) -> bool {
    missing_required_tags(group, space).is_empty()
}

pub fn space_fits_enrollment(space: &Space, enrollment: u32) -> bool {
    space.capacity >= enrollment
}

pub fn space_compatible_with_group(space: &Space, group: &Group) -> bool {
    space_fits_enrollment(space, group.students) && space_matches_required_tags(space, group)
}
