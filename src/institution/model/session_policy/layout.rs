use super::model::SessionPolicy;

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
