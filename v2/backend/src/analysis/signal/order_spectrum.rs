use rustfft::{FftPlanner, num_complex::Complex};
use crate::analysis::signal::resampling::{compute_shaft_angle, resample_to_angle_domain};

pub struct OrderSpectrumResult {
    pub order: Vec<f64>,
    pub magnitude: Vec<f64>,
}

fn hann_window(n: usize) -> Vec<f64> {
    (0..n)
        .map(|i| 0.5 * (1.0 - (2.0 * std::f64::consts::PI * i as f64 / (n as f64 - 1.0)).cos()))
        .collect()
}

pub fn compute_order_spectrum(
    signal: &[f64],
    time_s: &[f64],
    rpm: &[f64],
    samples_per_rev: usize,
) -> OrderSpectrumResult {
    let theta = compute_shaft_angle(time_s, rpm);
    let (_, signal_uniform) = resample_to_angle_domain(signal, &theta, samples_per_rev);

    let n = signal_uniform.len();
    let win = hann_window(n);
    let win_sum: f64 = win.iter().sum();

    let mut buf: Vec<Complex<f64>> = signal_uniform.iter().zip(win.iter())
        .map(|(s, w)| Complex { re: s * w, im: 0.0 })
        .collect();

    let mut planner = FftPlanner::new();
    let fft = planner.plan_fft_forward(n);
    fft.process(&mut buf);

    let n_out = n / 2 + 1;
    let scale = 2.0 / win_sum;

    // Spacing is 1/samples_per_rev revolutions, so rfftfreq gives orders directly
    let order: Vec<f64> = (0..n_out)
        .map(|i| i as f64 * samples_per_rev as f64 / n as f64)
        .collect();

    let mut magnitude: Vec<f64> = buf[..n_out].iter().map(|c| c.norm() * scale).collect();
    if !magnitude.is_empty() {
        magnitude[0] /= 2.0;
    }

    OrderSpectrumResult { order, magnitude }
}

pub fn peak_magnitude_near_order(result: &OrderSpectrumResult, target_order: f64, tolerance: f64) -> f64 {
    result.order.iter().zip(result.magnitude.iter())
        .filter(|(o, _)| (*o - target_order).abs() <= tolerance)
        .map(|(_, m)| *m)
        .fold(0.0_f64, f64::max)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn order_1_peak_at_constant_rpm() {
        // A signal with one cycle per revolution should peak at order 1
        let rpm = 600.0_f64;
        let sample_rate = 10_000.0_f64;
        let freq_hz = rpm / 60.0;
        let n = 10_000usize;
        let signal: Vec<f64> = (0..n)
            .map(|i| (2.0 * std::f64::consts::PI * freq_hz * i as f64 / sample_rate).sin())
            .collect();
        let time_s: Vec<f64> = (0..n).map(|i| i as f64 / sample_rate).collect();
        let rpms = vec![rpm; n];

        let result = compute_order_spectrum(&signal, &time_s, &rpms, 360);
        let peak = peak_magnitude_near_order(&result, 1.0, 0.5);
        assert!(peak > 0.3, "peak at order 1 = {peak}");
    }
}
