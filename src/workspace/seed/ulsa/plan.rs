use crate::institution::plan::{SessionAssignment, WeeklyPlan};
use crate::temporal::Weekday;

use super::template::at;

pub(super) fn ulsa_plan() -> WeeklyPlan {
    WeeklyPlan::new(vec![
        SessionAssignment::new(
            "mate-1-A1-G1",
            0,
            Weekday::Monday,
            at(8, 0),
            "a101",
            "t-mate",
        ),
        SessionAssignment::new(
            "mate-1-A1-G1",
            1,
            Weekday::Tuesday,
            at(10, 0),
            "a101",
            "t-mate",
        ),
        SessionAssignment::new(
            "prog-1-A1-G1",
            0,
            Weekday::Monday,
            at(13, 0),
            "lab",
            "t-mate",
        ),
        SessionAssignment::new(
            "dibujo-1-A1-G1",
            0,
            Weekday::Thursday,
            at(8, 0),
            "taller",
            "t-dibujo",
        ),
        SessionAssignment::new(
            "dibujo-1-A1-G1",
            1,
            Weekday::Thursday,
            at(10, 0),
            "taller",
            "t-dibujo",
        ),
        SessionAssignment::new(
            "ingles-1-A1-G1",
            0,
            Weekday::Wednesday,
            at(8, 50),
            "a101",
            "t-ingles",
        ),
        SessionAssignment::new(
            "ingles-1-A1-G1",
            1,
            Weekday::Thursday,
            at(13, 0),
            "a101",
            "t-ingles",
        ),
    ])
}
