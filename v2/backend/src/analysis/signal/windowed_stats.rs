use crate::analysis::signal::stats::{compute_stats, SignalStats};
use serde::Serialize;
use std::collections::HashMap;

pub const DEFAULT_N_WINDOWS: usize = 10;
const MIN_SAMPLES_PER_WINDOW: usize = 8;

#[derive(Debug, Serialize)]
pub struct WindowedStatsResult {
    pub max: HashMap<String, f64>,
    pub avg: HashMap<String, f64>,
    pub n_windows: usize,
}

fn stats_to_map(s: &SignalStats) -> HashMap<String, f64> {
    let mut m = HashMap::new();
    m.insert("mean".into(), s.mean);
    m.insert("variance".into(), s.variance);
    m.insert("skewness".into(), s.skewness);
    m.insert("kurtosis".into(), s.kurtosis);
    m.insert("rms".into(), s.rms);
    m.insert("peak".into(), s.peak);
    m.insert("crest".into(), s.crest);
    m
}

pub fn compute_windowed_stats(signal: &[f64], n_windows: usize) -> Result<WindowedStatsResult, String> {
    if n_windows < 1 {
        return Err(format!("n_windows must be >= 1, got {n_windows}"));
    }
    if signal.len() / n_windows < MIN_SAMPLES_PER_WINDOW {
        return Err(format!(
            "n_windows={n_windows} too fine for signal length {} (< {MIN_SAMPLES_PER_WINDOW} samples/window)",
            signal.len()
        ));
    }

    let chunk_size = signal.len() / n_windows;
    let per_window: Vec<SignalStats> = (0..n_windows)
        .map(|i| {
            let start = i * chunk_size;
            let end = if i == n_windows - 1 { signal.len() } else { start + chunk_size };
            compute_stats(&signal[start..end])
        })
        .collect();

    let keys = ["mean", "variance", "skewness", "kurtosis", "rms", "peak", "crest"];

    let mut max = HashMap::new();
    let mut avg = HashMap::new();
    for key in keys {
        let vals: Vec<f64> = per_window.iter().map(|s| *stats_to_map(s).get(key).unwrap()).collect();
        max.insert(key.to_string(), vals.iter().cloned().fold(f64::NEG_INFINITY, f64::max));
        avg.insert(key.to_string(), vals.iter().sum::<f64>() / vals.len() as f64);
    }

    Ok(WindowedStatsResult { max, avg, n_windows })
}
