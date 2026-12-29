use crate::temporal::day::BlockKind;
use crate::temporal::time::{DTime, DTimeSpan};

use super::{all_ulsa_presets, ulsa_2026, ulsa_2027};

fn at(hour: u8, minutes: u8) -> DTime {
    DTime::new(hour, minutes, 0).expect("hora válida")
}

#[test]
fn los_presets_son_validos() {
    for preset in all_ulsa_presets() {
        let schedule = preset.template().build().unwrap();
        let lunch = schedule
            .blocks()
            .iter()
            .find(|block| block.kind() == BlockKind::EatingBreak)
            .unwrap();

        assert_eq!(lunch.duration(), DTimeSpan::from_minutes(80));
    }
}

#[test]
fn ulsa_2026_y_2027_difieren_en_el_inicio() {
    assert_eq!(ulsa_2026().start, at(8, 0));
    assert_eq!(ulsa_2027().start, at(8, 10));
    assert_eq!(ulsa_2026().end, at(17, 0));
    assert_eq!(ulsa_2027().end, at(17, 0));
}
