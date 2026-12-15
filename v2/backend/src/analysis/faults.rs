use serde::Serialize;

#[derive(Debug, Serialize, Default)]
pub struct FaultFlags {
    pub crash_noise: bool,
    pub slippage: bool,
}

/// Detect crash noise: broadband RMS spike above threshold.
pub fn detect_crash_noise(rms: f64, baseline_rms: f64, ratio_threshold: f64) -> bool {
    rms > baseline_rms * ratio_threshold
}

/// Detect slippage: RPM drop fraction exceeds threshold.
pub fn detect_slippage(rpm_measured: f64, rpm_commanded: f64, threshold: f64) -> bool {
    let drop = (rpm_commanded - rpm_measured).abs() / rpm_commanded.max(1.0);
    drop > threshold
}
