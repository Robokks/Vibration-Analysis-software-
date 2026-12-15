use rustfft::{FftPlanner, num_complex::Complex};

pub struct SpectrumResult {
    pub freq: Vec<f64>,
    pub magnitude: Vec<f64>,
}

/// Hann window coefficients for n samples.
/// Periodic Hann window (sum = N/2), preferred for spectral analysis.
fn hann_window(n: usize) -> Vec<f64> {
    (0..n)
        .map(|i| 0.5 * (1.0 - (2.0 * std::f64::consts::PI * i as f64 / n as f64).cos()))
        .collect()
}

/// Windowed FFT (Hann), amplitude-corrected.
/// Returns one-sided (rfft-equivalent) magnitude spectrum.
pub fn compute_fft(x: &[f64], sample_rate_hz: f64) -> SpectrumResult {
    let n = x.len();
    let win = hann_window(n);
    let win_sum: f64 = win.iter().sum();

    // Apply window
    let mut buf: Vec<Complex<f64>> = x.iter().zip(win.iter())
        .map(|(s, w)| Complex { re: s * w, im: 0.0 })
        .collect();

    let mut planner = FftPlanner::new();
    let fft = planner.plan_fft_forward(n);
    fft.process(&mut buf);

    // One-sided (n/2 + 1 bins)
    let n_out = n / 2 + 1;
    let scale = 2.0 / win_sum;

    let freq: Vec<f64> = (0..n_out)
        .map(|i| i as f64 * sample_rate_hz / n as f64)
        .collect();

    let mut magnitude: Vec<f64> = buf[..n_out].iter()
        .map(|c| c.norm() * scale)
        .collect();

    // DC bin should not be doubled
    if !magnitude.is_empty() {
        magnitude[0] /= 2.0;
    }

    SpectrumResult { freq, magnitude }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sine_peak_at_correct_bin() {
        let sample_rate = 1000.0_f64;
        let freq_hz = 50.0_f64;
        let n = 2048;
        let x: Vec<f64> = (0..n)
            .map(|i| (2.0 * std::f64::consts::PI * freq_hz * i as f64 / sample_rate).sin())
            .collect();
        let result = compute_fft(&x, sample_rate);
        // Find the peak bin
        let peak_idx = result.magnitude.iter().enumerate()
            .max_by(|a, b| a.1.partial_cmp(b.1).unwrap())
            .map(|(i, _)| i)
            .unwrap();
        let peak_freq = result.freq[peak_idx];
        assert!((peak_freq - freq_hz).abs() < 1.0, "peak at {peak_freq}, expected {freq_hz}");
    }

    #[test]
    fn amplitude_recovery() {
        // n=4000, fs=1000, freq=100 → bin 400 (exact integer bin → no leakage)
        let sample_rate = 1000.0_f64;
        let freq_hz = 100.0_f64;
        let n = 4000_usize; // 100 * n / fs = 400 exactly
        let x: Vec<f64> = (0..n)
            .map(|i| (2.0 * std::f64::consts::PI * freq_hz * i as f64 / sample_rate).sin())
            .collect();
        let result = compute_fft(&x, sample_rate);
        let peak = result.magnitude.iter().cloned().fold(0.0_f64, f64::max);
        assert!((peak - 1.0).abs() < 0.05, "amplitude {peak}, expected ~1.0");
    }
}
