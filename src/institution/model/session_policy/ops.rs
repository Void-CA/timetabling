use crate::institution::model::Section;

use super::defaults::{
    default_aligned_start_periods, default_allow_break_crossing, default_distinct_days_threshold,
    default_layout_rules, default_max_session_periods,
};
use super::model::SessionPolicy;

impl Default for SessionPolicy {
    fn default() -> Self {
        Self::ulsa_default()
    }
}

impl SessionPolicy {
    pub fn ulsa_default() -> Self {
        Self {
            layout_rules: default_layout_rules(),
            max_session_periods: default_max_session_periods(),
            aligned_start_periods: default_aligned_start_periods(),
            allow_break_crossing: default_allow_break_crossing(),
            allow_eating_break_crossing: false,
            distinct_days_threshold: default_distinct_days_threshold(),
        }
    }

    pub fn layout_for(&self, weekly_periods: u32) -> Option<&[u32]> {
        self.layout_rules
            .iter()
            .find(|rule| rule.weekly_periods == weekly_periods)
            .map(|rule| rule.layout.as_slice())
    }

    pub fn valid_override(&self, weekly_periods: u32, layout: &[u32]) -> bool {
        self.layout_for(weekly_periods).is_some()
            && !layout.is_empty()
            && layout
                .iter()
                .all(|periods| (1..=self.max_session_periods).contains(periods))
            && layout.iter().copied().sum::<u32>() == weekly_periods
    }

    pub fn resolve_layout(&self, section: &Section) -> Option<Vec<u32>> {
        match &section.session_layout_override {
            Some(layout) => self
                .valid_override(section.weekly_periods, layout)
                .then(|| layout.clone()),
            None => self
                .layout_for(section.weekly_periods)
                .map(|layout| layout.to_vec()),
        }
    }

    pub fn requires_aligned_start(&self, periods: u32) -> bool {
        self.aligned_start_periods.contains(&periods)
    }

    pub fn requires_distinct_days(&self, weekly_periods: u32) -> bool {
        self.distinct_days_threshold
            .is_some_and(|threshold| weekly_periods > threshold)
    }
}
