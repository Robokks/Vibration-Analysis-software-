use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct XChartResult {
    pub mean: f64,
    pub ucl: f64,
    pub lcl: f64,
    pub points: Vec<f64>,
    pub out_of_control: Vec<bool>,
}

/// Shewhart X-bar chart: UCL/LCL at ±3σ.
pub fn compute_xchart(values: &[f64]) -> XChartResult {
    let n = values.len() as f64;
    let mean = values.iter().sum::<f64>() / n;
    let std = (values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / n).sqrt();
    let ucl = mean + 3.0 * std;
    let lcl = mean - 3.0 * std;
    let out_of_control = values.iter().map(|v| *v > ucl || *v < lcl).collect();
    XChartResult { mean, ucl, lcl, points: values.to_vec(), out_of_control }
}
