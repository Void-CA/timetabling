use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeacherLoadPolicyDto {
    #[serde(default = "default_recommended")]
    pub recommended_weekly_periods: u32,
    #[serde(default = "default_alert")]
    pub alert_after_weekly_periods: u32,
}

fn default_recommended() -> u32 {
    20
}

fn default_alert() -> u32 {
    30
}

impl Default for TeacherLoadPolicyDto {
    fn default() -> Self {
        Self {
            recommended_weekly_periods: default_recommended(),
            alert_after_weekly_periods: default_alert(),
        }
    }
}
