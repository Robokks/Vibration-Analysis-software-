use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct SignalStats {
    pub mean: f64,
    pub variance: f64,
    pub skewness: f64,
    pub kurtosis: f64,  // Pearson (normal ≈ 3)
    pub rms: f64,
    pub peak: f64,
    pub crest: f64,
}

pub fn compute_stats(x: &[f64]) -> SignalStats {
    let n = x.len() as f64;
    let mean = x.iter().sum::<f64>() / n;
    let variance = x.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / n;
    let std_dev = variance.sqrt();
    let rms = (x.iter().map(|v| v * v).sum::<f64>() / n).sqrt();
    let peak = x.iter().map(|v| v.abs()).fold(0.0_f64, f64::max);
    let crest = if rms > 0.0 { peak / rms } else { 0.0 };

    // Skewness: E[(x-mean)^3] / std^3
    let skewness = if std_dev > 0.0 {
        x.iter().map(|v| ((v - mean) / std_dev).powi(3)).sum::<f64>() / n
    } else {
        0.0
    };

    // Kurtosis: Pearson = E[(x-mean)^4] / std^4  (normal ≈ 3)
    let kurtosis = if std_dev > 0.0 {
        x.iter().map(|v| ((v - mean) / std_dev).powi(4)).sum::<f64>() / n
    } else {
        0.0
    };

    SignalStats { mean, variance, skewness, kurtosis, rms, peak, crest }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sine_rms() {
        // RMS of a full-cycle sine = 1/sqrt(2)
        let n = 10_000;
        let x: Vec<f64> = (0..n).map(|i| (2.0 * std::f64::consts::PI * i as f64 / n as f64).sin()).collect();
        let stats = compute_stats(&x);
        let expected_rms = 1.0 / 2.0_f64.sqrt();
        assert!((stats.rms - expected_rms).abs() < 1e-3);
    }

    #[test]
    fn constant_signal_variance_zero() {
        let x = vec![3.0_f64; 100];
        let stats = compute_stats(&x);
        assert!(stats.variance.abs() < 1e-15);
        assert!((stats.mean - 3.0).abs() < 1e-15);
    }

    #[test]
    fn crest_factor_sine() {
        let n = 10_000;
        let x: Vec<f64> = (0..n).map(|i| (2.0 * std::f64::consts::PI * i as f64 / n as f64).sin()).collect();
        let stats = compute_stats(&x);
        // Crest of sine ≈ sqrt(2)
        assert!((stats.crest - 2.0_f64.sqrt()).abs() < 0.01);
    }
}
