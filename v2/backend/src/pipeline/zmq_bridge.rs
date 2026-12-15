use crate::types::PlcState;
use std::sync::{Arc, Mutex};
use std::sync::OnceLock;

static LAST_STATE: OnceLock<Arc<Mutex<PlcState>>> = OnceLock::new();

fn state_cell() -> &'static Arc<Mutex<PlcState>> {
    LAST_STATE.get_or_init(|| {
        Arc::new(Mutex::new(PlcState {
            state: "IDLE".to_string(),
            nvh_cmd: None,
            serial_number: None,
            model_id: None,
        }))
    })
}

pub fn last_plc_state() -> PlcState {
    let lock = state_cell().lock().unwrap();
    PlcState {
        state: lock.state.clone(),
        nvh_cmd: lock.nvh_cmd.clone(),
        serial_number: lock.serial_number.clone(),
        model_id: lock.model_id.clone(),
    }
}

pub fn update_plc_state(new_state: PlcState) {
    let mut lock = state_cell().lock().unwrap();
    *lock = new_state;
}
