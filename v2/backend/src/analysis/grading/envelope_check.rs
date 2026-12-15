use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct EnvelopeResult {
    pub ok: bool,
    pub value: f64,
    pub band_min: f64,
    pub band_max: f64,
}

pub fn check_envelope(value: f64, band_min: f64, band_max: f64) -> EnvelopeResult {
    EnvelopeResult {
        ok: value >= band_min && value <= band_max,
        value,
        band_min,
        band_max,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn in_band_passes() {
        let r = check_envelope(5.0, 0.0, 10.0);
        assert!(r.ok);
    }

    #[test]
    fn above_band_fails() {
        let r = check_envelope(11.0, 0.0, 10.0);
        assert!(!r.ok);
    }
}
