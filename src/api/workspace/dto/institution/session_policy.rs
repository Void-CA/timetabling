use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionLayoutRuleDto {
    pub weekly_periods: u32,
    pub layout: Vec<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionPolicyDto {
    #[serde(default = "default_layout_rules")]
    pub layout_rules: Vec<SessionLayoutRuleDto>,
    #[serde(default = "default_max_session_periods")]
    pub max_session_periods: u32,
    #[serde(default = "default_aligned_start_periods")]
    pub aligned_start_periods: Vec<u32>,
    #[serde(default = "default_allow_break_crossing")]
    pub allow_break_crossing: bool,
    #[serde(default)]
    pub allow_eating_break_crossing: bool,
    #[serde(default = "default_distinct_days_threshold")]
    pub distinct_days_threshold: Option<u32>,
}

impl Default for SessionPolicyDto {
    fn default() -> Self {
        Self {
            layout_rules: default_layout_rules(),
            max_session_periods: default_max_session_periods(),
            aligned_start_periods: default_aligned_start_periods(),
            allow_break_crossing: default_allow_break_crossing(),
            allow_eating_break_crossing: false,
            distinct_days_threshold: default_distinct_days_threshold(),
        }
    }
}

fn default_layout_rules() -> Vec<SessionLayoutRuleDto> {
    vec![
        SessionLayoutRuleDto {
            weekly_periods: 1,
            layout: vec![1],
        },
        SessionLayoutRuleDto {
            weekly_periods: 2,
            layout: vec![2],
        },
        SessionLayoutRuleDto {
            weekly_periods: 3,
            layout: vec![3],
        },
        SessionLayoutRuleDto {
            weekly_periods: 4,
            layout: vec![2, 2],
        },
        SessionLayoutRuleDto {
            weekly_periods: 5,
            layout: vec![3, 2],
        },
        SessionLayoutRuleDto {
            weekly_periods: 6,
            layout: vec![2, 2, 2],
        },
    ]
}

fn default_max_session_periods() -> u32 {
    3
}

fn default_aligned_start_periods() -> Vec<u32> {
    vec![2]
}

fn default_allow_break_crossing() -> bool {
    true
}

fn default_distinct_days_threshold() -> Option<u32> {
    Some(3)
}
