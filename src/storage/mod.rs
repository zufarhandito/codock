use crate::core::state::SaveData;
use chrono::Utc;
use directories::ProjectDirs;
use std::fs;
use std::path::{Path, PathBuf};

pub fn default_data_dir() -> PathBuf {
    if let Some(proj) = ProjectDirs::from("com", "codock", "codock") {
        return proj.data_dir().to_path_buf();
    }
    PathBuf::from(".")
}

pub fn default_save_path() -> PathBuf {
    default_data_dir().join("save_data.json")
}

pub fn default_sync_db_path(mock_mode: bool) -> PathBuf {
    if mock_mode {
        default_data_dir().join("codock_sync_mock.db")
    } else {
        default_data_dir().join("codock_sync.db")
    }
}

pub fn default_avatar_dir() -> PathBuf {
    default_data_dir().join("avatars")
}

pub fn default_updates_dir() -> PathBuf {
    default_data_dir().join("updates")
}

pub fn load_save(path: &Path) -> SaveData {
    match fs::read_to_string(path) {
        Ok(raw) => serde_json::from_str::<SaveData>(&raw).unwrap_or_default(),
        Err(_) => SaveData::default(),
    }
}

/// Atomic save: write to sibling `.tmp` file then rename/replace destination.
pub fn write_save_atomic(path: &Path, data: &SaveData) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|e| format!("create_dir_all failed: {e}"))?;
        }
    }
    let json = serde_json::to_string_pretty(data).map_err(|e| format!("serialize failed: {e}"))?;
    let tmp_path = path.with_extension("json.tmp");
    fs::write(&tmp_path, json).map_err(|e| format!("write tmp failed: {e}"))?;

    // On Windows, fs::rename fails if target exists; remove target only after tmp succeeded.
    #[cfg(windows)]
    {
        if path.exists() {
            let _ = fs::remove_file(path);
        }
    }
    fs::rename(&tmp_path, path).map_err(|e| format!("atomic rename failed: {e}"))?;
    Ok(())
}

pub fn touch_save_timestamp(save: &mut SaveData) {
    save.updated_at = Utc::now().timestamp();
}
