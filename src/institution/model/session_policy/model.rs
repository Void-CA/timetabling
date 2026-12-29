use serde::{Deserialize, Serialize};

use super::defaults::{
    default_aligned_start_periods, default_allow_break_crossing, default_distinct_days_threshold,
    default_layout_rules, default_max_session_periods,
};

/// Regla que deriva las sesiones semanales de una carga en períodos.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionLayoutRule {
    pub weekly_periods: u32,
    pub layout: Vec<u32>,
}

/// Política institucional para descomponer cargas y ubicar sesiones.
///
/// Los valores por defecto reproducen el perfil ULSA; una institución puede
/// declarar otra política sin cambiar el código del dominio.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionPolicy {
    #[serde(default = "default_layout_rules")]
    pub layout_rules: Vec<SessionLayoutRule>,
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
