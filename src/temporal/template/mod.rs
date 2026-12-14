mod model;
mod ops;
mod pause;

#[cfg(test)]
mod tests;

pub use self::model::{DayTemplate, TemplateError};
pub use self::pause::{PauseRule, break_pause, eating_break_pause};
