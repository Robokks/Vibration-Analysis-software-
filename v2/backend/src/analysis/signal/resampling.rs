use std::f64::consts::PI;

/// Cumulative trapezoidal integral (mimics scipy.integrate.cumulative_trapezoid with initial=0).
fn cumtrapz(y: &[f64], x: &[f64]) -> Vec<f64> {
    let mut out = vec![0.0; y.len()];
    for i in 1..y.len() {
        let dx = x[i] - x[i - 1];
        out[i] = out[i - 1] + 0.5 * (y[i - 1] + y[i]) * dx;
    }
    out
}

/// theta(t) = ∫ 2π·rpm(t)/60 dt  (radians)
pub fn compute_shaft_angle(time_s: &[f64], rpm: &[f64]) -> Vec<f64> {
    let omega: Vec<f64> = rpm.iter().map(|r| 2.0 * PI * r / 60.0).collect();
    cumtrapz(&omega, time_s)
}

/// Resample `signal` onto a uniform shaft-angle grid.
/// Returns (theta_uniform, signal_resampled).
pub fn resample_to_angle_domain(
    signal: &[f64],
    theta: &[f64],
    samples_per_rev: usize,
) -> (Vec<f64>, Vec<f64>) {
    let n_revs = theta.last().copied().unwrap_or(0.0) / (2.0 * PI);
    let n_samples = ((n_revs * samples_per_rev as f64).floor() as usize).max(2);
    let step = 2.0 * PI / samples_per_rev as f64;

    let theta_uniform: Vec<f64> = (0..n_samples).map(|i| i as f64 * step).collect();
    let signal_resampled: Vec<f64> = theta_uniform.iter().map(|&t| interp(t, theta, signal)).collect();

    (theta_uniform, signal_resampled)
}

fn interp(t: f64, x: &[f64], y: &[f64]) -> f64 {
    if t <= x[0] { return y[0]; }
    if t >= *x.last().unwrap() { return *y.last().unwrap(); }
    let idx = x.partition_point(|&v| v <= t).saturating_sub(1);
    let x0 = x[idx]; let x1 = x[idx + 1];
    let y0 = y[idx]; let y1 = y[idx + 1];
    y0 + (y1 - y0) * (t - x0) / (x1 - x0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constant_rpm_angle_is_linear() {
        let n = 100;
        let rpm = 600.0_f64;
        let time_s: Vec<f64> = (0..n).map(|i| i as f64 * 0.001).collect();
        let rpms = vec![rpm; n];
        let theta = compute_shaft_angle(&time_s, &rpms);
        // At constant 600 RPM = 10 rev/s, after 0.099s we expect ~0.99 revs = ~6.22 rad
        let expected = 2.0 * PI * rpm / 60.0 * 0.099;
        assert!((theta.last().unwrap() - expected).abs() < 0.01);
    }
}
