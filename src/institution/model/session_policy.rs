use serde::{Deserialize, Serialize};

use super::section::Section;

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

fn default_layout_rules() -> Vec<SessionLayoutRule> {
    vec![
        SessionLayoutRule {
            weekly_periods: 1,
            layout: vec![1],
        },
        SessionLayoutRule {
            weekly_periods: 2,
            layout: vec![2],
        },
        SessionLayoutRule {
            weekly_periods: 3,
            layout: vec![3],
        },
        SessionLayoutRule {
            weekly_periods: 4,
            layout: vec![2, 2],
        },
        SessionLayoutRule {
            weekly_periods: 5,
            layout: vec![3, 2],
        },
        SessionLayoutRule {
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

/// Patrón institucional por defecto (ULSA) de descomposición de la carga semanal.
///
/// La carga de 7 períodos observada en el as-is es una anomalía y queda fuera
/// del perfil por defecto. Otras políticas pueden habilitarla vía
/// `SessionPolicy`.
pub fn session_layout(weekly_periods: u32) -> Option<&'static [u32]> {
    match weekly_periods {
        1 => Some(&[1]),
        2 => Some(&[2]),
        3 => Some(&[3]),
        4 => Some(&[2, 2]),
        5 => Some(&[3, 2]),
        6 => Some(&[2, 2, 2]),
        _ => None,
    }
}

/// Valida un override de layout con el perfil institucional por defecto.
pub fn valid_session_layout_override(weekly_periods: u32, layout: &[u32]) -> bool {
    SessionPolicy::default().valid_override(weekly_periods, layout)
}
