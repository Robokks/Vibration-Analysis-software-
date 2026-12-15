use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct DetailedRow {
    pub parameter_name: String,
    pub value: f64,
    pub band_min: f64,
    pub band_max: f64,
    pub pass: bool,
    pub g_level: String,
}

pub fn build_detailed(_dc_id: i64) -> Vec<DetailedRow> {
    // TODO: run full 49-parameter grading and return per-param rows
    vec![]
}
