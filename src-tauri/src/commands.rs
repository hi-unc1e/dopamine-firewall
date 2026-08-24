use crate::state::{Config, Gate, StatusView};
use crate::AppState;
use std::sync::atomic::Ordering;
use tauri::{Manager, State};

pub fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("系统时间早于 1970")
        .as_millis() as i64
}

type CmdResult = Result<StatusView, String>;

fn view(state: &State<AppState>, gate: &mut Gate, now: i64, active: Option<bool>) -> StatusView {
    gate.settle(now);
    let mut v = gate.status(now, active);
    v.save_warning = state.save_warning.load(Ordering::Relaxed);
    v
}

fn persist(state: &State<AppState>, gate: &Gate) {
    let failed = state.store.save_sessions(&gate.sessions).is_err();
    state.save_warning.store(failed, Ordering::Relaxed);
}

#[tauri::command]
pub fn get_status(state: State<AppState>) -> CmdResult {
    let now = now_ms();
    let mut gate = state.gate.lock().unwrap();
    Ok(view(&state, &mut gate, now, None))
}

#[tauri::command]
pub fn start_intake(state: State<AppState>) -> CmdResult {
    let now = now_ms();
    let mut gate = state.gate.lock().unwrap();
    gate.start_intake().map_err(|e| e.to_string())?;
    Ok(view(&state, &mut gate, now, None))
}

#[tauri::command]
pub fn cancel_intake(state: State<AppState>) -> CmdResult {
    let now = now_ms();
    let mut gate = state.gate.lock().unwrap();
    gate.cancel_intake().map_err(|e| e.to_string())?;
    Ok(view(&state, &mut gate, now, None))
}

#[tauri::command]
pub fn begin_writing(state: State<AppState>, concept: String) -> CmdResult {
    let now = now_ms();
    let mut gate = state.gate.lock().unwrap();
    gate.begin_writing(now, &concept).map_err(|e| e.to_string())?;
    persist(&state, &gate);
    Ok(view(&state, &mut gate, now, None))
}

#[tauri::command]
pub fn heartbeat(state: State<AppState>, typing_active: bool) -> CmdResult {
    let now = now_ms();
    let mut gate = state.gate.lock().unwrap();
    gate.heartbeat(now, typing_active).map_err(|e| e.to_string())?;
    Ok(view(&state, &mut gate, now, Some(typing_active)))
}

#[tauri::command]
pub fn complete(state: State<AppState>, essay: String) -> CmdResult {
    let now = now_ms();
    let mut gate = state.gate.lock().unwrap();
    gate.complete(now, &essay).map_err(|e| e.to_string())?;
    persist(&state, &gate);
    Ok(view(&state, &mut gate, now, None))
}

#[tauri::command]
pub fn abandon(state: State<AppState>) -> CmdResult {
    let now = now_ms();
    let mut gate = state.gate.lock().unwrap();
    gate.abandon().map_err(|e| e.to_string())?;
    persist(&state, &gate);
    Ok(view(&state, &mut gate, now, None))
}

#[tauri::command]
pub fn seal_early(state: State<AppState>) -> CmdResult {
    let now = now_ms();
    let mut gate = state.gate.lock().unwrap();
    gate.seal_early(now).map_err(|e| e.to_string())?;
    persist(&state, &gate);
    Ok(view(&state, &mut gate, now, None))
}

#[tauri::command]
pub fn get_config(state: State<AppState>) -> Result<Config, String> {
    Ok(state.gate.lock().unwrap().config)
}

#[tauri::command]
pub fn set_config(state: State<AppState>, config: Config) -> Result<Config, String> {
    if config.writing_minutes == 0
        || config.min_chars == 0
        || config.release_minutes == 0
        || config.idle_timeout_secs == 0
    {
        return Err("配置项必须全部大于 0".into());
    }
    state.store.save_config(&config).map_err(|e| e.to_string())?;
    state.gate.lock().unwrap().config = config;
    Ok(config)
}

pub fn tray_seal(app: &tauri::AppHandle) {
    let state = app.state::<AppState>();
    let now = now_ms();
    let mut gate = state.gate.lock().unwrap();
    let _ = gate.seal_early(now);
    persist(&state, &gate);
}
