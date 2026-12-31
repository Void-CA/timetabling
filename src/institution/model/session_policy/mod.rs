use serde::{Deserialize, Serialize};

use crate::institution::model::Group;

/// Reglas de sesión fijas del perfil ULSA.
///
/// No es configuración institucional: el modelo está adaptado a ULSA. Una
/// sección puede declarar excepciones explícitas por grupo (layout manual o
/// sesiones en el mismo día).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SessionPolicy;

impl SessionPolicy {
    pub const MAX_SESSION_PERIODS: u32 = 3;
    pub const ALIGNED_START_PERIODS: &'static [u32] = &[2];
    pub const ALLOW_BREAK_CROSSING: bool = true;
    pub const ALLOW_EATING_BREAK_CROSSING: bool = false;
    pub const DISTINCT_DAYS_THRESHOLD: Option<u32> = Some(3);

    /// Deriva el desglose de una carga semanal en sesiones (menor cantidad,
    /// reparto balanceado, sesiones más largas primero).
    pub fn layout_for(&self, weekly_periods: u32) -> Option<Vec<u32>> {
        if weekly_periods == 0 || Self::MAX_SESSION_PERIODS == 0 {
            return None;
        }

        let session_count = weekly_periods.div_ceil(Self::MAX_SESSION_PERIODS);
        let base = weekly_periods / session_count;
        let remainder = weekly_periods % session_count;

        Some(
            (0..session_count)
                .map(|index| base + u32::from(index < remainder))
                .collect(),
        )
    }

    pub fn valid_override(&self, weekly_periods: u32, layout: &[u32]) -> bool {
        self.layout_for(weekly_periods).is_some()
            && !layout.is_empty()
            && layout
                .iter()
                .all(|periods| (1..=Self::MAX_SESSION_PERIODS).contains(periods))
            && layout.iter().copied().sum::<u32>() == weekly_periods
    }

    pub fn resolve_layout(&self, group: &Group) -> Option<Vec<u32>> {
        match &group.session_layout_override {
            Some(layout) => self
                .valid_override(group.weekly_periods, layout)
                .then(|| layout.clone()),
            None => self.layout_for(group.weekly_periods),
        }
    }

    pub fn requires_aligned_start(&self, periods: u32) -> bool {
        Self::ALIGNED_START_PERIODS.contains(&periods)
    }

    pub fn requires_distinct_days(&self, weekly_periods: u32) -> bool {
        Self::DISTINCT_DAYS_THRESHOLD.is_some_and(|threshold| weekly_periods > threshold)
    }
}

/// Desglose por defecto de una carga semanal en sesiones.
pub fn session_layout(weekly_periods: u32) -> Option<Vec<u32>> {
    SessionPolicy.layout_for(weekly_periods)
}

/// Valida un override de layout con el perfil ULSA.
pub fn valid_session_layout_override(weekly_periods: u32, layout: &[u32]) -> bool {
    SessionPolicy.valid_override(weekly_periods, layout)
}
