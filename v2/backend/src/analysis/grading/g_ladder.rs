use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct GLadder {
    pub mean_value: f64,
    pub delta_value: f64,
    pub delta_percent: f64,
}

impl GLadder {
    pub fn g_level_value(&self, n: u8) -> f64 {
        assert!((1..=10).contains(&n), "g_level must be 1–10");
        self.mean_value + (n as f64 - 5.0) * self.delta_value
    }
}

pub fn compute_g_ladder(mean_value: f64, band_min: f64, band_max: f64, full_scale: f64) -> GLadder {
    let delta_value = (band_max - band_min) / 2.0;
    let delta_percent = if full_scale != 0.0 { delta_value / full_scale * 100.0 } else { 0.0 };
    GLadder { mean_value, delta_value, delta_percent }
}

pub fn classify_g_level(ladder: &GLadder, value: f64) -> u8 {
    (1u8..=10)
        .min_by(|&a, &b| {
            let da = (value - ladder.g_level_value(a)).abs();
            let db = (value - ladder.g_level_value(b)).abs();
            da.partial_cmp(&db).unwrap()
        })
        .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn g5_at_mean() {
        let ladder = compute_g_ladder(5.0, 4.0, 6.0, 10.0);
        assert_eq!(classify_g_level(&ladder, 5.0), 5);
    }

    #[test]
    fn above_mean_higher_g_level() {
        let ladder = compute_g_ladder(5.0, 4.0, 6.0, 10.0);
        let level = classify_g_level(&ladder, 6.0);
        assert!(level > 5, "expected G>5 for value above mean, got G{level}");
    }
}
