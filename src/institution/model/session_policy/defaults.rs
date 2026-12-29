use super::model::SessionLayoutRule;

pub(super) fn default_layout_rules() -> Vec<SessionLayoutRule> {
    vec![
        SessionLayoutRule {
            weekly_periods: 1,
            layout: vec![1],
        },
        SessionLayoutRule {
            weekly_periods: 2,
            layout: vec![2],
        },
        SessionLayoutRule {
            weekly_periods: 3,
            layout: vec![3],
        },
        SessionLayoutRule {
            weekly_periods: 4,
            layout: vec![2, 2],
        },
        SessionLayoutRule {
            weekly_periods: 5,
            layout: vec![3, 2],
        },
        SessionLayoutRule {
            weekly_periods: 6,
            layout: vec![2, 2, 2],
        },
    ]
}

pub(super) fn default_max_session_periods() -> u32 {
    3
}

pub(super) fn default_aligned_start_periods() -> Vec<u32> {
    vec![2]
}

pub(super) fn default_allow_break_crossing() -> bool {
    true
}

pub(super) fn default_distinct_days_threshold() -> Option<u32> {
    Some(3)
}
