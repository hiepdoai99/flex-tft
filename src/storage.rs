use crate::{
    data::{validate_dataset, validate_state, MAX_JSON_BYTES},
    model::*,
};
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
};

pub fn default_directory() -> PathBuf {
    if let Some(path) = std::env::var_os("APPDATA") {
        return PathBuf::from(path).join("FlexTFT");
    }
    if let Some(path) = std::env::var_os("XDG_DATA_HOME") {
        return PathBuf::from(path).join("flex-tft");
    }
    if let Some(path) = std::env::var_os("HOME") {
        return PathBuf::from(path).join(".local/share/flex-tft");
    }
    PathBuf::from(".local")
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, String> {
    let file =
        fs::File::open(path).map_err(|e| format!("Không mở được {}: {e}", path.display()))?;
    let mut content = Vec::new();
    file.take(MAX_JSON_BYTES + 1)
        .read_to_end(&mut content)
        .map_err(|e| e.to_string())?;
    if content.len() as u64 > MAX_JSON_BYTES {
        return Err("File lớn hơn 4 MB".into());
    }
    serde_json::from_slice(&content).map_err(|e| format!("JSON không hợp lệ: {e}"))
}

pub fn load_dataset(path: &Path) -> Result<Dataset, String> {
    let d = read_json(path)?;
    validate_dataset(&d)?;
    Ok(d)
}

pub fn load_state(path: &Path, data: &Dataset) -> Result<GameState, String> {
    let state = read_json(path)?;
    validate_state(&state, data)?;
    Ok(state)
}

pub fn save_state(path: &Path, state: &GameState, data: &Dataset) -> Result<(), String> {
    validate_state(state, data)?;
    write_json(path, state)
}

pub fn load_dataset_cache() -> Option<Dataset> {
    load_dataset(&default_directory().join("dataset-cache.json"))
        .ok()
        .filter(|d| !d.demo && d.set == "Set 19")
}

pub fn cache_dataset(data: &Dataset) -> Result<(), String> {
    validate_dataset(data)?;
    write_json(&default_directory().join("dataset-cache.json"), data)
}

fn write_json(path: &Path, value: &impl serde::Serialize) -> Result<(), String> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    // Write and sync before replacing the saved state. Use a backup for Windows,
    // where std::fs::rename cannot replace an existing destination.
    let temp = path.with_extension("json.tmp");
    let backup = path.with_extension("json.bak");
    let bytes = serde_json::to_vec_pretty(value).map_err(|e| e.to_string())?;
    let mut file = fs::File::create(&temp).map_err(|e| e.to_string())?;
    file.write_all(&bytes).map_err(|e| e.to_string())?;
    file.sync_all().map_err(|e| e.to_string())?;
    drop(file);
    if path.exists() {
        fs::rename(path, &backup).map_err(|e| e.to_string())?;
    }
    if let Err(error) = fs::rename(&temp, path) {
        if backup.exists() {
            let _ = fs::rename(&backup, path);
        }
        return Err(error.to_string());
    }
    if backup.exists() {
        let _ = fs::remove_file(backup);
    }
    Ok(())
}
