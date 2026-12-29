use crate::temporal::day::BlockKind;
use crate::temporal::template::LunchPolicy;

pub(crate) fn block_kind_name(kind: BlockKind) -> &'static str {
    match kind {
        BlockKind::Academic => "academic",
        BlockKind::Break => "break",
        BlockKind::EatingBreak => "eatingBreak",
        BlockKind::Unavailable => "unavailable",
    }
}

pub(crate) fn lunch_policy_name(policy: LunchPolicy) -> &'static str {
    match policy {
        LunchPolicy::Always => "always",
        LunchPolicy::RequiredIfAtLeast(_) => "requiredFrom6Hours",
        LunchPolicy::Optional => "optional",
    }
}
