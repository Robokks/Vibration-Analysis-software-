use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct HistogramResult {
    pub bin_edges: Vec<f64>,
    pub counts: Vec<usize>,
    pub n_bins: usize,
}

/// Equi-width histogram using Sturges' rule for bin count.
pub fn compute_histogram(values: &[f64], n_bins: Option<usize>) -> HistogramResult {
    let n = values.len();
    let bins = n_bins.unwrap_or_else(|| (n as f64).log2().ceil() as usize + 1).max(1);

    let min = values.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = values.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let width = if (max - min).abs() < 1e-15 { 1.0 } else { (max - min) / bins as f64 };

    let bin_edges: Vec<f64> = (0..=bins).map(|i| min + i as f64 * width).collect();
    let mut counts = vec![0usize; bins];
    for &v in values {
        let idx = ((v - min) / width) as usize;
        let idx = idx.min(bins - 1);
        counts[idx] += 1;
    }
    HistogramResult { bin_edges, counts, n_bins: bins }
}
