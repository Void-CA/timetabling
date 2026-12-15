use std::collections::BTreeSet;

use super::resolved::Resolved;
use super::violation::{AssignmentRef, OverlapKind, Violation};

pub(super) fn validate_overlaps(resolved: &[Resolved], violations: &mut Vec<Violation>) {
    for (index, first) in resolved.iter().enumerate() {
        for second in &resolved[index + 1..] {
            if first.weekday != second.weekday {
                continue;
            }

            if !(first.start < second.end && second.start < first.end) {
                continue;
            }

            let first_ref = AssignmentRef::new(&first.section_id, first.session_index);
            let second_ref = AssignmentRef::new(&second.section_id, second.session_index);

            if first.teacher_id == second.teacher_id {
                violations.push(Violation::Overlap {
                    kind: OverlapKind::Teacher(first.teacher_id.clone()),
                    weekday: first.weekday,
                    first: first_ref.clone(),
                    second: second_ref.clone(),
                });
            }

            if first.space_id == second.space_id {
                violations.push(Violation::Overlap {
                    kind: OverlapKind::Space(first.space_id.clone()),
                    weekday: first.weekday,
                    first: first_ref.clone(),
                    second: second_ref.clone(),
                });
            }

            let second_groups: BTreeSet<&str> =
                second.group_ids.iter().map(String::as_str).collect();

            for group_id in &first.group_ids {
                if second_groups.contains(group_id.as_str()) {
                    violations.push(Violation::Overlap {
                        kind: OverlapKind::StudentGroup(group_id.clone()),
                        weekday: first.weekday,
                        first: first_ref.clone(),
                        second: second_ref.clone(),
                    });
                }
            }
        }
    }
}
