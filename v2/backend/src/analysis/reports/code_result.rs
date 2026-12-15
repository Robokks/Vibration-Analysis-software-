use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct CodeResultRow {
    pub serial_no: String,
    pub result_code: String,
    pub description: String,
}

pub fn build_code_result(_dc_id: i64) -> Vec<CodeResultRow> {
    // TODO: map fault flags + grade to result code table
    vec![]
}
