use rustfft::{FftPlanner, num_complex::Complex};

pub struct StftResult {
    pub freq: Vec<f64>,
    pub time: Vec<f64>,
    pub magnitude: Vec<Vec<f64>>,  // [n_freq][n_frames]
}

fn hann_window(n: usize) -> Vec<f64> {
    (0..n)
        .map(|i| 0.5 * (1.0 - (2.0 * std::f64::consts::PI * i as f64 / (n as f64 - 1.0)).cos()))
        .collect()
}

pub fn compute_stft(
    signal: &[f64],
    sample_rate_hz: f64,
    nperseg: usize,
    noverlap: Option<usize>,
) -> StftResult {
    let noverlap = noverlap.unwrap_or(nperseg / 2);
    let hop = nperseg - noverlap;
    let win = hann_window(nperseg);
    let win_sum: f64 = win.iter().sum();
    let n_freq = nperseg / 2 + 1;

    let n_frames = if signal.len() >= nperseg { (signal.len() - nperseg) / hop + 1 } else { 0 };
    let freq: Vec<f64> = (0..n_freq).map(|i| i as f64 * sample_rate_hz / nperseg as f64).collect();

    let mut planner = FftPlanner::new();
    let fft = planner.plan_fft_forward(nperseg);

    let mut time = Vec::with_capacity(n_frames);
    let mut magnitude = vec![vec![0.0_f64; n_frames]; n_freq];

    for frame_idx in 0..n_frames {
        let start = frame_idx * hop;
        let mut buf: Vec<Complex<f64>> = signal[start..start + nperseg]
            .iter().zip(win.iter())
            .map(|(s, w)| Complex { re: s * w, im: 0.0 })
            .collect();
        fft.process(&mut buf);
        let scale = 2.0 / win_sum;
        for fi in 0..n_freq {
            magnitude[fi][frame_idx] = buf[fi].norm() * scale;
        }
        time.push((start + nperseg / 2) as f64 / sample_rate_hz);
    }

    StftResult { freq, time, magnitude }
}
