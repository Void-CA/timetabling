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
    let policy = institution.session_policy();

    for item in resolved_assignments {
        let Some(group) = institution.group(&item.group_id) else {
            continue;
        };

        if !policy.requires_distinct_days(group.weekly_periods) || group.allow_same_day_sessions {
            continue;
        }

        if !seen.insert((item.group_id.as_str(), item.weekday))
            && reported.insert(item.group_id.as_str())
        {
            violations.push(Violation::SameDaySessions {
                group_id: item.group_id.clone(),
                weekday: item.weekday,
            });
        }
    }
}
