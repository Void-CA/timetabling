use std::collections::BTreeSet;

use crate::institution::model::Institution;
use crate::temporal::Weekday;

use super::resolved::ResolvedAssignment;
use super::violation::Violation;

pub(super) fn validate_same_day_distribution(
    resolved_assignments: &[ResolvedAssignment],
    institution: &Institution,
    violations: &mut Vec<Violation>,
) {
    let mut seen: BTreeSet<(&str, Weekday)> = BTreeSet::new();
    let mut reported: BTreeSet<&str> = BTreeSet::new();

    for item in resolved_assignments {
        let Some(section) = institution.section(&item.section_id) else {
            continue;
        };

        if !institution
            .session_policy
            .requires_distinct_days(section.weekly_periods)
            || section.allow_same_day_sessions
        {
            continue;
        }

        if !seen.insert((item.section_id.as_str(), item.weekday))
            && reported.insert(item.section_id.as_str())
        {
            violations.push(Violation::SameDaySessions {
                section_id: item.section_id.clone(),
                weekday: item.weekday,
            });
        }
    }
}
