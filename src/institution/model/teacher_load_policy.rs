/// Política blanda de carga docente semanal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct TeacherLoadPolicy {
    pub recommended_weekly_periods: u32,
    pub alert_after_weekly_periods: u32,
}

impl Default for TeacherLoadPolicy {
    fn default() -> Self {
        Self {
            recommended_weekly_periods: 20,
            alert_after_weekly_periods: 30,
        }
    }
}
