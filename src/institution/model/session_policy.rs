/// Patrón institucional de descomposición de la carga semanal en sesiones.
///
/// La carga de 7 períodos observada en el as-is es una anomalía y queda fuera.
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

/// Valida un override de layout de sesiones para una carga semanal dada.
pub fn valid_session_layout_override(weekly_periods: u32, layout: &[u32]) -> bool {
    session_layout(weekly_periods).is_some()
        && !layout.is_empty()
        && layout.iter().all(|periods| (1..=3).contains(periods))
        && layout.iter().copied().sum::<u32>() == weekly_periods
}
