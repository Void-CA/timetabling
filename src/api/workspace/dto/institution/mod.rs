mod academic;
mod availability;
mod calendar;
mod demands;
mod institution;
mod resources;

pub(crate) use self::academic::{AreaDto, CurriculumEntryDto, ProgramDto, SubjectDto};
pub(crate) use self::availability::AvailabilityWindowDto;
pub(crate) use self::calendar::{
    CalendarDto, DayPatternDto, PauseDto, PauseStartWindowDto, ReservedWindowDto,
};
pub(crate) use self::demands::{DemandDto, GroupDto};
pub(crate) use self::institution::InstitutionDto;
pub(crate) use self::resources::{SpaceDto, TeacherDto};
