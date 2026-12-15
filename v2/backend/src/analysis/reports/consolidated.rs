use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct ConsolidatedRow {
    pub serial_no: String,
    pub model_name: String,
    pub test_date: String,
    pub overall_grade: String,
    pub pass_fail: String,
}

pub fn build_consolidated(_rows: &[crate::types::DcRecord]) -> Vec<ConsolidatedRow> {
    // TODO: aggregate grading results per DC record
    vec![]
}
