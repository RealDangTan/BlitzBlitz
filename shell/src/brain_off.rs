//! Trên điện thoại chưa có AI, giọng nói và MCP: những thứ này chỉ chạy trên máy tính.

use blitz_core::t;
use crate::Places;
use blitz_core::Id;
use blitz_core::act::Draft;
use blitz_core::wire::{AiLogin, AiModel, AiState, AiTool, Door, DoorFor, LinkCall, LinkTool, Oops, Plan, Tracing, Turn, VoicePack};

pub struct Brain;

impl Brain {
    pub fn new(_: &Places) -> Brain {
        Brain
    }
}

fn pc_only<T>() -> Result<T, Oops> {
    Err(Oops(t!("Chỗ này chạy trên máy tính. Trên điện thoại bạn gõ giúp mình nhé.").into()))
}

#[tauri::command]
pub fn ai_state() -> AiState {
    AiState { codex: AiLogin::Missing, claude: AiLogin::Missing, api: AiLogin::Missing, ..AiState::default() }
}

#[tauri::command]
pub fn ai_login(_kind: AiTool) -> Result<AiLogin, Oops> {
    pc_only()
}

#[tauri::command]
pub fn api_key(_base: String, _key: String) -> Result<AiLogin, Oops> {
    pc_only()
}

#[tauri::command]
pub fn api_models(_base: String) -> Result<Vec<AiModel>, Oops> {
    pc_only()
}

#[tauri::command]
pub fn link_read(_id: Id, _at: String, _secret: Option<String>) -> Result<Vec<LinkTool>, Oops> {
    pc_only()
}

#[tauri::command]
pub fn link_forget(_id: Id, _at: String) -> Result<(), Oops> {
    pc_only()
}

#[tauri::command]
pub fn door() -> Door {
    Door::default()
}

#[tauri::command]
pub fn door_words(_how: DoorFor) -> Result<String, Oops> {
    pc_only()
}

#[tauri::command]
pub fn door_renew() -> Result<(), Oops> {
    pc_only()
}

#[tauri::command]
pub fn ai_chat(_turns: Vec<Turn>, _board: Option<Id>, _calls: Vec<LinkCall>) -> Result<Plan, Oops> {
    pc_only()
}

#[tauri::command]
pub fn ai_draft(_said: String) -> Result<Plan, Oops> {
    pc_only()
}

#[tauri::command]
pub fn ai_myself(_text: String) -> Result<String, Oops> {
    pc_only()
}

#[tauri::command]
pub fn ai_stop() {}

#[tauri::command]
pub fn ai_traces() -> Tracing {
    Tracing::default()
}

#[tauri::command]
pub fn quick(text: String) -> Draft {
    Draft { title: text.trim().into(), ..Draft::default() }
}

#[tauri::command]
pub fn voice_pack() -> VoicePack {
    VoicePack::default()
}

#[tauri::command]
pub fn voice_get() -> Result<(), Oops> {
    pc_only()
}

#[tauri::command]
pub fn voice_stop() {}

#[tauri::command]
pub fn voice_remove() {}

#[tauri::command]
pub fn voice_hear() -> Result<String, Oops> {
    pc_only()
}
