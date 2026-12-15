use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct SummaryRow {
    pub parameter_name: String,
    pub mean: f64,
    pub std: f64,
    pub n: usize,
    pub ucl: f64,
    pub lcl: f64,
}

pub fn build_summary(_parameter: &str, _values: &[f64]) -> SummaryRow {
    // TODO: compute SPC summary from accumulated parameter values
    SummaryRow {
        parameter_name: _parameter.to_string(),
        mean: 0.0,
        std: 0.0,
        n: _values.len(),
        ucl: 0.0,
        lcl: 0.0,
    }
}
