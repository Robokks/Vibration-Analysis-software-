pub const STANDARD_GRAVITY_MPS2: f64 = 9.80665;
pub const DB_REFERENCE_MPS2: f64 = 1e-6;
const DB_FLOOR_MPS2: f64 = 1e-12;

pub fn g_to_mps2(value_g: f64) -> f64 {
    value_g * STANDARD_GRAVITY_MPS2
}

pub fn to_db_mps2(value_mps2: f64, reference_mps2: Option<f64>) -> f64 {
    let reference = reference_mps2.unwrap_or(DB_REFERENCE_MPS2);
    let magnitude = value_mps2.abs().max(DB_FLOOR_MPS2);
    20.0 * (magnitude / reference).log10()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn g_to_mps2_one_g() {
        let v = g_to_mps2(1.0);
        assert!((v - 9.80665).abs() < 1e-10);
    }

    #[test]
    fn to_db_zero_clamps_to_floor() {
        let v = to_db_mps2(0.0, None);
        assert!(v.is_finite());
        assert!(v < -100.0);
    }

    #[test]
    fn to_db_reference_level() {
        // 1e-6 m/s^2 at the reference should be 0 dB
        let v = to_db_mps2(DB_REFERENCE_MPS2, None);
        assert!((v - 0.0).abs() < 1e-10);
    }
}
