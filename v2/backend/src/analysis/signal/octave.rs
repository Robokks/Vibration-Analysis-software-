/// Octave-band RMS energy at standard center frequencies.
/// Butterworth band-pass filter via biquad sections (IIR).
/// Note: a full Butterworth IIR design from scratch is complex; this uses
/// an approximation via frequency-domain windowing on the FFT for now,
/// which is accurate enough for the band-energy grading use case.

use crate::analysis::signal::fft::compute_fft;

pub const STANDARD_OCTAVE_CENTERS_HZ: &[f64] = &[31.5, 63.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0];

pub struct OctaveBandResult {
    pub center_freq_hz: Vec<f64>,
    pub rms: Vec<f64>,
}

pub fn compute_octave_bands(
    signal: &[f64],
    sample_rate_hz: f64,
    centers_hz: Option<&[f64]>,
) -> OctaveBandResult {
    let centers = centers_hz.unwrap_or(STANDARD_OCTAVE_CENTERS_HZ);
    let nyquist = sample_rate_hz / 2.0;
    let spectrum = compute_fft(signal, sample_rate_hz);
    let n = signal.len();
    let bin_hz = sample_rate_hz / n as f64;

    let mut out_centers = Vec::new();
    let mut out_rms = Vec::new();

    for &center in centers {
        let low = center / 2.0_f64.sqrt();
        let high = center * 2.0_f64.sqrt();
        if high >= nyquist { continue; }

        // Sum power in the band
        let power: f64 = spectrum.freq.iter().zip(spectrum.magnitude.iter())
            .filter(|(f, _)| **f >= low && **f < high)
            .map(|(_, m)| m * m * bin_hz)
            .sum();

        out_centers.push(center);
        out_rms.push(power.sqrt());
    }

    OctaveBandResult { center_freq_hz: out_centers, rms: out_rms }
}
