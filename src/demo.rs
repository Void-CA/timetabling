use crate::presets::ulsa_2026;
use crate::temporal::template::DayTemplate;

pub fn ulsa() -> DayTemplate {
    ulsa_2026().template()
}
