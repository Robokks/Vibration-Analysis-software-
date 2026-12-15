/// Gear mesh frequency: shaft_rpm / 60 * teeth
pub fn gear_mesh_freq(shaft_rpm: f64, teeth: u32) -> f64 {
    shaft_rpm / 60.0 * teeth as f64
}

/// Harmonic order frequencies up to `max_order`.
pub fn harmonic_orders(fundamental_hz: f64, max_order: u32) -> Vec<f64> {
    (1..=max_order).map(|n| fundamental_hz * n as f64).collect()
}

/// Gear ratio from driver to driven teeth counts.
pub fn gear_ratio(driver_teeth: u32, driven_teeth: u32) -> f64 {
    driver_teeth as f64 / driven_teeth as f64
}
