use std::collections::BTreeMap;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GroupGenerationOptions {
    pub max_group_size: u32,
    pub group_counts: BTreeMap<String, u32>,
}
