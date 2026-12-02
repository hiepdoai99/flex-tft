use crate::{
    data::{validate_dataset, validate_state, MAX_JSON_BYTES},
    model::{Dataset, GameState},
};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize)]
struct SavedSession {
    dataset: Dataset,
    state: GameState,
}

fn local_storage() -> Result<web_sys::Storage, String> {
    web_sys::window()
        .ok_or("Không có cửa sổ trình duyệt")?
        .local_storage()
        .map_err(|_| "Trình duyệt không cho phép lưu dữ liệu")?
        .ok_or_else(|| "Trình duyệt không hỗ trợ lưu dữ liệu".into())
}

fn key(path: &Path) -> String {
    format!("flex-tft:v1:{}", path.display())
}

pub fn default_directory() -> PathBuf {
    PathBuf::from("browser")
}

pub fn has_saved_state(path: &Path) -> bool {
    local_storage()
        .and_then(|s| {
            s.get_item(&key(path))
                .map_err(|_| "Không đọc được bản lưu".into())
        })
        .ok()
        .flatten()
        .is_some()
}

fn read_session(path: &Path) -> Result<SavedSession, String> {
    let text = local_storage()?
        .get_item(&key(path))
        .map_err(|_| "Không đọc được bản lưu")?
        .ok_or("Chưa có bản lưu trong trình duyệt này")?;
    if text.len() as u64 > 2 * MAX_JSON_BYTES {
        return Err("Bản lưu quá lớn".into());
    }
    let saved: SavedSession =
        serde_json::from_str(&text).map_err(|_| "Bản lưu bị hỏng hoặc không tương thích")?;
    validate_dataset(&saved.dataset)?;
    validate_state(&saved.state, &saved.dataset)?;
    Ok(saved)
}

pub fn saved_dataset() -> Option<Dataset> {
    read_session(&default_directory().join("session.json"))
        .ok()
        .map(|s| s.dataset)
}

pub fn parse_dataset(text: &str) -> Result<Dataset, String> {
    crate::data::parse_dataset(text)
}

pub fn load_dataset_cache() -> Option<Dataset> {
    let text = local_storage()
        .ok()?
        .get_item("flex-tft:catalog:v1")
        .ok()??;
    crate::data::parse_dataset(&text)
        .ok()
        .filter(|d| !d.demo && d.set == "Set 19")
}

pub fn cache_dataset(data: &Dataset) -> Result<(), String> {
    validate_dataset(data)?;
    let text = serde_json::to_string(data).map_err(|e| e.to_string())?;
    local_storage()?
        .set_item("flex-tft:catalog:v1", &text)
        .map_err(|_| "Không lưu được cache trình duyệt".into())
}

pub fn load_state(path: &Path, data: &Dataset) -> Result<GameState, String> {
    let saved = read_session(path)?;
    validate_state(&saved.state, data)?;
    Ok(saved.state)
}

pub fn save_state(path: &Path, state: &GameState, data: &Dataset) -> Result<(), String> {
    validate_state(state, data)?;
    let json = serde_json::to_string(&SavedSession {
        dataset: data.clone(),
        state: state.clone(),
    })
    .map_err(|e| e.to_string())?;
    local_storage()?
        .set_item(&key(path), &json)
        .map_err(|_| "Không lưu được. Bộ nhớ trình duyệt có thể đã đầy hoặc bị chặn.".into())
}
