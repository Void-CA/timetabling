pub(super) fn ratio(used: u32, total: u32) -> f32 {
    if total == 0 {
        0.0
    } else {
        used as f32 / total as f32
    }
}
