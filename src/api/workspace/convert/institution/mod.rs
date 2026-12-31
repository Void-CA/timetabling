mod academic;
mod assemble;
mod availability;
mod calendar;
mod demands;
mod error;
mod resources;
mod serialize;

pub(crate) use self::assemble::institution_from_dto;
pub(crate) use self::serialize::institution_to_dto;
