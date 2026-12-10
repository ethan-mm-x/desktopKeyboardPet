use crate::pet::PetState;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveData {
    pub pet: PetState,
}

impl Default for SaveData {
    fn default() -> Self {
        Self {
            pet: PetState::default(),
        }
    }
}

pub fn save_path(app_data: &PathBuf) -> PathBuf {
    app_data.join("save.json")
}

pub fn load(app_data: &PathBuf) -> SaveData {
    let path = save_path(app_data);
    if !path.exists() {
        return SaveData::default();
    }
    match fs::read_to_string(&path) {
        Ok(raw) => serde_json::from_str(&raw).unwrap_or_default(),
        Err(_) => SaveData::default(),
    }
}

pub fn persist(app_data: &PathBuf, data: &SaveData) -> Result<(), String> {
    fs::create_dir_all(app_data).map_err(|e| e.to_string())?;
    let path = save_path(app_data);
    let raw = serde_json::to_string_pretty(data).map_err(|e| e.to_string())?;
    fs::write(path, raw).map_err(|e| e.to_string())
}
