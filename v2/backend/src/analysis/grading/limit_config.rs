use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LimitConfigValue {
    pub mean_value: f64,
    pub limit_low: f64,
    pub limit_high: f64,
    pub full_scale: f64,
    pub threshold_low: f64,
    pub threshold_high: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct LimitCheckResult {
    pub ok: bool,
    pub value: f64,
    pub effective_low: f64,
    pub effective_high: f64,
    pub g_level: u8,
}

pub fn check_value_with_threshold(value: f64, cfg: &LimitConfigValue) -> LimitCheckResult {
    let effective_low = cfg.limit_low - cfg.threshold_low;
    let effective_high = cfg.limit_high + cfg.threshold_high;
    let ok = value >= effective_low && value <= effective_high;

    let ladder = crate::analysis::grading::g_ladder::compute_g_ladder(
        cfg.mean_value, cfg.limit_low, cfg.limit_high, cfg.full_scale,
    );
    let g_level = crate::analysis::grading::g_ladder::classify_g_level(&ladder, value);

    LimitCheckResult { ok, value, effective_low, effective_high, g_level }
}

/// "Import From MASTER" — seeds limit_low/limit_high from master band stats,
/// threshold defaulted to 0 pending manual tuning.
pub fn import_limit_config_from_masters(
    masters: &HashMap<String, MasterSignatureStats>,
) -> HashMap<String, LimitConfigValue> {
    masters.iter().map(|(name, m)| (
        name.clone(),
        LimitConfigValue {
            mean_value: m.mean_value,
            limit_low: m.band_min,
            limit_high: m.band_max,
            full_scale: m.full_scale,
            threshold_low: 0.0,
            threshold_high: 0.0,
        }
    )).collect()
}

#[derive(Debug, Clone)]
pub struct MasterSignatureStats {
    pub mean_value: f64,
    pub band_min: f64,
    pub band_max: f64,
    pub full_scale: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn value_in_band_passes() {
        let cfg = LimitConfigValue {
            mean_value: 5.0, limit_low: 3.0, limit_high: 7.0,
            full_scale: 10.0, threshold_low: 0.0, threshold_high: 0.0,
        };
        let r = check_value_with_threshold(5.0, &cfg);
        assert!(r.ok);
    }

    #[test]
    fn threshold_widens_band() {
        let cfg = LimitConfigValue {
            mean_value: 5.0, limit_low: 3.0, limit_high: 7.0,
            full_scale: 10.0, threshold_low: 1.0, threshold_high: 1.0,
        };
        let r = check_value_with_threshold(2.5, &cfg); // outside limit but within threshold
        assert!(r.ok);
        assert!((r.effective_low - 2.0).abs() < 1e-10);
    }
}
