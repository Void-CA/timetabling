mod area;
mod availability;
mod curriculum;
mod demand;
mod enrollment;
mod program;
mod space;
mod subject;
mod teacher;

pub(crate) use self::area::apply_area;
pub(crate) use self::availability::apply_availability;
pub(crate) use self::curriculum::apply_curriculum_entry;
pub(crate) use self::demand::apply_demand;
pub(crate) use self::enrollment::apply_enrollment;
pub(crate) use self::program::apply_program;
pub(crate) use self::space::apply_space;
pub(crate) use self::subject::apply_subject;
pub(crate) use self::teacher::apply_teacher;
