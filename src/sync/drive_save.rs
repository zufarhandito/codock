//! Free Cloud Save via Google Drive hidden `appDataFolder` (`codock_save_v1.json`)
//! with smart timestamp/progress merge and automatic `save_data.backup.json` safety.

use crate::core::state::SaveData;
use crate::storage;
use serde::Deserialize;
use std::path::Path;
use std::time::Duration;

pub const CLOUD_SAVE_FILENAME: &str = "codock_save_v1.json";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CloudMergeDecision {
    PullCloud,
    PushLocal,
    InSync,
}

fn is_fresh_default_save(save: &SaveData) -> bool {
    save.stats.total_focus_minutes == 0
        && save.stats.completed_sessions == 0
        && save.rod_level == 1
        && save.basket_level == 1
        && save.collection.is_empty()
        && save.basket.is_empty()
        && save.coins <= 25
}

/// Compare local `save_data.json` vs cloud `codock_save_v1.json` without ever wiping progress.
pub fn decide_cloud_merge(local: &SaveData, cloud: &SaveData) -> CloudMergeDecision {
    if local == cloud {
        return CloudMergeDecision::InSync;
    }

    // If local is fresh default state and cloud has real progress -> pull cloud
    if is_fresh_default_save(local) && !is_fresh_default_save(cloud) {
        return CloudMergeDecision::PullCloud;
    }
    if is_fresh_default_save(cloud) && !is_fresh_default_save(local) {
        return CloudMergeDecision::PushLocal;
    }

    // Compare `updated_at` and `total_focus_minutes` safely:
    // Never downgrade strictly higher offline focus progress unless cloud is both newer AND >= progress.
    if cloud.updated_at > local.updated_at {
        if local.stats.total_focus_minutes > cloud.stats.total_focus_minutes {
            return CloudMergeDecision::PushLocal;
        }
        return CloudMergeDecision::PullCloud;
    }

    if local.updated_at > cloud.updated_at {
        if cloud.stats.total_focus_minutes > local.stats.total_focus_minutes {
            return CloudMergeDecision::PullCloud;
        }
        return CloudMergeDecision::PushLocal;
    }

    // Equal timestamps: prefer higher focus minutes / sessions / coins
    if cloud.stats.total_focus_minutes > local.stats.total_focus_minutes
        || cloud.stats.completed_sessions > local.stats.completed_sessions
        || cloud.coins > local.coins
    {
        CloudMergeDecision::PullCloud
    } else {
        CloudMergeDecision::PushLocal
    }
}

/// Backup existing local `save_data.json` as `save_data.backup.json` before replacing with cloud save.
pub fn apply_cloud_save_with_backup(save_path: &Path, cloud: &SaveData) -> Result<(), String> {
    let mut merged = cloud.clone();
    if save_path.exists() {
        let backup_path = save_path.with_file_name("save_data.backup.json");
        std::fs::copy(save_path, &backup_path)
            .map_err(|e| format!("Failed to create save_data.backup.json: {e}"))?;
        if let Ok(raw) = std::fs::read_to_string(save_path) {
            if let Ok(local_save) = serde_json::from_str::<SaveData>(&raw) {
                crate::core::journal::merge_monotonic_journal(&mut merged, &local_save);
            }
        }
    }
    storage::write_save_atomic(save_path, &merged)
}

#[derive(Debug, Deserialize)]
struct DriveFileList {
    #[serde(default)]
    files: Vec<DriveFileEntry>,
}

#[derive(Debug, Deserialize)]
struct DriveFileEntry {
    id: String,
    #[serde(default)]
    #[allow(dead_code)]
    name: String,
}

fn find_cloud_save_file_id(access_token: &str) -> Result<Option<String>, String> {
    let url = format!(
        "https://www.googleapis.com/drive/v3/files?spaces=appDataFolder&q=name%3D%27{}%27&fields=files(id,name)&pageSize=5",
        CLOUD_SAVE_FILENAME
    );
    let resp = ureq::get(&url)
        .set("Authorization", &format!("Bearer {access_token}"))
        .timeout(Duration::from_secs(15))
        .call()
        .map_err(|e| format!("Drive list failed: {e}"))?;
    let list: DriveFileList = resp
        .into_json()
        .map_err(|e| format!("Drive list JSON failed: {e}"))?;
    Ok(list.files.into_iter().next().map(|f| f.id))
}

pub fn download_cloud_save(access_token: &str) -> Result<Option<(String, SaveData)>, String> {
    let Some(file_id) = find_cloud_save_file_id(access_token)? else {
        return Ok(None);
    };
    let url = format!(
        "https://www.googleapis.com/drive/v3/files/{}?alt=media",
        file_id
    );
    let resp = ureq::get(&url)
        .set("Authorization", &format!("Bearer {access_token}"))
        .timeout(Duration::from_secs(15))
        .call()
        .map_err(|e| format!("Drive download failed: {e}"))?;
    let raw = resp
        .into_string()
        .map_err(|e| format!("Drive read failed: {e}"))?;
    let parsed: SaveData =
        serde_json::from_str(&raw).map_err(|e| format!("Cloud save JSON invalid: {e}"))?;
    Ok(Some((file_id, parsed)))
}

pub fn upload_cloud_save(
    access_token: &str,
    existing_file_id: Option<&str>,
    save: &SaveData,
) -> Result<String, String> {
    let json_body =
        serde_json::to_string_pretty(save).map_err(|e| format!("Save serialize failed: {e}"))?;

    if let Some(file_id) = existing_file_id {
        let url = format!(
            "https://www.googleapis.com/upload/drive/v3/files/{}?uploadType=media",
            file_id
        );
        ureq::patch(&url)
            .set("Authorization", &format!("Bearer {access_token}"))
            .set("Content-Type", "application/json")
            .timeout(Duration::from_secs(20))
            .send_string(&json_body)
            .map_err(|e| format!("Drive update failed: {e}"))?;
        return Ok(file_id.to_string());
    }

    // Create new file inside hidden appDataFolder using multipart/related upload
    let boundary = "codock_appdata_boundary_v1";
    let metadata = serde_json::json!({
        "name": CLOUD_SAVE_FILENAME,
        "parents": ["appDataFolder"]
    })
    .to_string();
    let body = format!(
        "--{b}\r\nContent-Type: application/json; charset=UTF-8\r\n\r\n{meta}\r\n--{b}\r\nContent-Type: application/json\r\n\r\n{data}\r\n--{b}--\r\n",
        b = boundary,
        meta = metadata,
        data = json_body
    );

    let resp = ureq::post(
        "https://www.googleapis.com/upload/drive/v3/files?uploadType=multipart&fields=id",
    )
    .set("Authorization", &format!("Bearer {access_token}"))
    .set(
        "Content-Type",
        &format!("multipart/related; boundary={boundary}"),
    )
    .timeout(Duration::from_secs(20))
    .send_string(&body)
    .map_err(|e| format!("Drive upload failed: {e}"))?;

    let created: DriveFileEntry = resp
        .into_json()
        .map_err(|e| format!("Drive create JSON failed: {e}"))?;
    Ok(created.id)
}
