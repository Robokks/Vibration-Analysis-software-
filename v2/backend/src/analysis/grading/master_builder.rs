use std::collections::HashMap;
use crate::analysis::grading::limit_config::MasterSignatureStats;

/// Build master signature stats from a collection of reference signal values per parameter.
pub fn build_master_signatures(
    reference_values: &HashMap<String, Vec<f64>>,
    full_scales: &HashMap<String, f64>,
) -> HashMap<String, MasterSignatureStats> {
    reference_values.iter().filter_map(|(name, vals)| {
        if vals.is_empty() { return None; }
        let n = vals.len() as f64;
        let mean = vals.iter().sum::<f64>() / n;
        let std = (vals.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / n).sqrt();
        let band_min = mean - 3.0 * std;
        let band_max = mean + 3.0 * std;
        let full_scale = *full_scales.get(name).unwrap_or(&10.0);
        Some((name.clone(), MasterSignatureStats { mean_value: mean, band_min, band_max, full_scale }))
    }).collect()
}
