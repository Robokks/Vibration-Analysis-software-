/// Order tracking via STFT: tracks `order * rpm(t) / 60` through the speed ramp.
/// Equivalent to the Python compute_order_tracking using scipy.signal.stft.

pub struct OrderTrackingResult {
    pub time_s: Vec<f64>,
    pub magnitude: Vec<f64>,
}

use rustfft::{FftPlanner, num_complex::Complex};

fn hann_window(n: usize) -> Vec<f64> {
    (0..n)
        .map(|i| 0.5 * (1.0 - (2.0 * std::f64::consts::PI * i as f64 / (n as f64 - 1.0)).cos()))
        .collect()
}

/// Linear interpolation of `rpm_signal` (sampled at `time_s`) to `t`.
fn interp(t: f64, time_s: &[f64], rpm_signal: &[f64]) -> f64 {
    if t <= time_s[0] { return rpm_signal[0]; }
    if t >= *time_s.last().unwrap() { return *rpm_signal.last().unwrap(); }
    let idx = time_s.partition_point(|&v| v <= t).saturating_sub(1);
    let t0 = time_s[idx];
    let t1 = time_s[idx + 1];
    let r0 = rpm_signal[idx];
    let r1 = rpm_signal[idx + 1];
    r0 + (r1 - r0) * (t - t0) / (t1 - t0)
}

/// Linear interpolation of a spectrum at a target frequency.
fn interp_spectrum(target_freq: f64, freq: &[f64], magnitude: &[f64]) -> f64 {
    if target_freq <= freq[0] { return magnitude[0]; }
    if target_freq >= *freq.last().unwrap() { return *magnitude.last().unwrap(); }
    let idx = freq.partition_point(|&v| v <= target_freq).saturating_sub(1);
    let f0 = freq[idx];
    let f1 = freq[idx + 1];
    let m0 = magnitude[idx];
    let m1 = magnitude[idx + 1];
    m0 + (m1 - m0) * (target_freq - f0) / (f1 - f0)
}

pub fn compute_order_tracking(
    signal: &[f64],
    time_s: &[f64],
    rpm: &[f64],
    sample_rate_hz: f64,
    order: f64,
    nperseg: usize,
    noverlap: Option<usize>,
) -> OrderTrackingResult {
    let noverlap = noverlap.unwrap_or(nperseg / 2);
    let hop = nperseg - noverlap;
    let win = hann_window(nperseg);
    let win_sum: f64 = win.iter().sum();

    let n_frames = if signal.len() >= nperseg {
        (signal.len() - nperseg) / hop + 1
    } else {
        0
    };

    let mut planner = FftPlanner::new();
    let fft = planner.plan_fft_forward(nperseg);
    let n_freq = nperseg / 2 + 1;

    let freq: Vec<f64> = (0..n_freq).map(|i| i as f64 * sample_rate_hz / nperseg as f64).collect();

    let mut out_time = Vec::with_capacity(n_frames);
    let mut out_mag = Vec::with_capacity(n_frames);

    for frame_idx in 0..n_frames {
        let start = frame_idx * hop;
        let mut buf: Vec<Complex<f64>> = signal[start..start + nperseg]
            .iter()
            .zip(win.iter())
            .map(|(s, w)| Complex { re: s * w, im: 0.0 })
            .collect();

        fft.process(&mut buf);

        // Single-sided magnitude * 2 (matches scipy.signal.stft convention)
        let magnitudes: Vec<f64> = buf[..n_freq].iter().map(|c| c.norm() * 2.0 / win_sum).collect();

        let frame_time = (start + nperseg / 2) as f64 / sample_rate_hz;
        let rpm_at_frame = interp(frame_time, time_s, rpm);
        let target_freq = order * rpm_at_frame / 60.0;
        let mag = interp_spectrum(target_freq, &freq, &magnitudes);

        out_time.push(frame_time);
        out_mag.push(mag);
    }

    OrderTrackingResult { time_s: out_time, magnitude: out_mag }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constant_rpm_tracks_fundamental() {
        let sample_rate = 1000.0_f64;
        let rpm = 600.0_f64; // 10 Hz fundamental (order 1 = 10 Hz)
        let freq_hz = rpm / 60.0;
        let n = 8192;
        let signal: Vec<f64> = (0..n)
            .map(|i| (2.0 * std::f64::consts::PI * freq_hz * i as f64 / sample_rate).sin())
            .collect();
        let time_s: Vec<f64> = (0..n).map(|i| i as f64 / sample_rate).collect();
        let rpm_signal = vec![rpm; n];
        let result = compute_order_tracking(&signal, &time_s, &rpm_signal, sample_rate, 1.0, 512, None);
        let mean_mag = result.magnitude.iter().sum::<f64>() / result.magnitude.len() as f64;
        assert!(mean_mag > 0.5, "mean magnitude {mean_mag} too low for 1g sine");
    }
}
