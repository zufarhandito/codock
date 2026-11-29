//! Pure-Rust non-blocking GitHub Releases Auto-Updater for Codock.
//!
//! Uses `ureq` (sync TLS) + `sha2` on a tiny background `std::thread` with `std::sync::mpsc`
//! (zero `tokio`, zero `reqwest`, zero UI blocking). Supports `--mock-update` for offline QA.

use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::Duration;

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const GITHUB_LATEST_RELEASE_URL: &str =
    "https://api.github.com/repos/zufarhandito/codock/releases/latest";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateInfo {
    pub version: String,
    pub notes: String,
    pub download_url: String,
    pub asset_name: String,
    pub sha256_url: Option<String>,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum UpdateStatus {
    #[default]
    Idle,
    Checking,
    UpToDate,
    Available(UpdateInfo),
    Downloading {
        version: String,
        downloaded: u64,
        total: u64,
    },
    Extracting {
        version: String,
    },
    ReadyToRestart {
        version: String,
        staging_dir: PathBuf,
    },
    Error(String),
}

impl UpdateStatus {
    pub fn has_attention(&self) -> bool {
        matches!(
            self,
            UpdateStatus::Available(_) | UpdateStatus::ReadyToRestart { .. }
        )
    }

    pub fn progress_ratio(&self) -> Option<f32> {
        match self {
            UpdateStatus::Downloading { downloaded, total, .. } => {
                if *total > 0 {
                    Some((*downloaded as f32 / *total as f32).clamp(0.0, 1.0))
                } else {
                    Some(0.0)
                }
            }
            UpdateStatus::Extracting { .. } => Some(0.98),
            UpdateStatus::ReadyToRestart { .. } => Some(1.0),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub enum UpdateCommand {
    CheckNow { manual: bool },
    StartDownload(UpdateInfo),
}

pub struct UpdateHandle {
    tx: Sender<UpdateCommand>,
    rx: Receiver<UpdateStatus>,
    pub mock_mode: bool,
}

impl UpdateHandle {
    pub fn spawn(updates_dir: PathBuf, mock_mode: bool) -> Self {
        let (cmd_tx, cmd_rx) = mpsc::channel::<UpdateCommand>();
        let (ev_tx, ev_rx) = mpsc::channel::<UpdateStatus>();
        let auto_tx = cmd_tx.clone();

        thread::Builder::new()
            .name("codock-updater".to_string())
            .spawn(move || {
                // Delay initial silent check ~3s so startup stays instantaneous
                thread::sleep(Duration::from_millis(if mock_mode { 400 } else { 3000 }));
                let _ = auto_tx.send(UpdateCommand::CheckNow { manual: false });

                while let Ok(cmd) = cmd_rx.recv() {
                    match cmd {
                        UpdateCommand::CheckNow { manual } => {
                            let _ = ev_tx.send(UpdateStatus::Checking);
                            if mock_mode {
                                thread::sleep(Duration::from_millis(250));
                                let _ = ev_tx.send(UpdateStatus::Available(mock_update_info()));
                                continue;
                            }
                            match fetch_latest_release(GITHUB_LATEST_RELEASE_URL) {
                                Ok(Some(info)) => {
                                    let _ = ev_tx.send(UpdateStatus::Available(info));
                                }
                                Ok(None) => {
                                    let _ = ev_tx.send(if manual {
                                        UpdateStatus::UpToDate
                                    } else {
                                        UpdateStatus::Idle
                                    });
                                }
                                Err(err) => {
                                    let _ = ev_tx.send(if manual {
                                        UpdateStatus::Error(err)
                                    } else {
                                        UpdateStatus::Idle
                                    });
                                }
                            }
                        }
                        UpdateCommand::StartDownload(info) => {
                            if mock_mode {
                                let total = info.size_bytes.max(3_600_000);
                                for step in 1..=12 {
                                    thread::sleep(Duration::from_millis(140));
                                    let _ = ev_tx.send(UpdateStatus::Downloading {
                                        version: info.version.clone(),
                                        downloaded: (total * step) / 12,
                                        total,
                                    });
                                }
                                let _ = ev_tx.send(UpdateStatus::Extracting {
                                    version: info.version.clone(),
                                });
                                thread::sleep(Duration::from_millis(260));
                                let _ = ev_tx.send(UpdateStatus::ReadyToRestart {
                                    version: info.version.clone(),
                                    staging_dir: updates_dir.join("mock_staging"),
                                });
                                continue;
                            }
                            match download_and_stage_update(&updates_dir, &info, &ev_tx) {
                                Ok(staging_dir) => {
                                    let _ = ev_tx.send(UpdateStatus::ReadyToRestart {
                                        version: info.version,
                                        staging_dir,
                                    });
                                }
                                Err(err) => {
                                    let _ = ev_tx.send(UpdateStatus::Error(err));
                                }
                            }
                        }
                    }
                }
            })
            .ok();

        Self {
            tx: cmd_tx,
            rx: ev_rx,
            mock_mode,
        }
    }

    pub fn send(&self, cmd: UpdateCommand) {
        let _ = self.tx.send(cmd);
    }

    pub fn drain(&self) -> Vec<UpdateStatus> {
        let mut out = Vec::new();
        while let Ok(st) = self.rx.try_recv() {
            out.push(st);
        }
        out
    }
}

pub fn mock_update_info() -> UpdateInfo {
    let (maj, min, pat) = parse_semver(CURRENT_VERSION).unwrap_or((0, 1, 0));
    UpdateInfo {
        version: format!("{}.{}.{}", maj, min, pat + 1),
        notes: "New cozy polish, faster auto-fishing feel, and smoother taskbar docking."
            .to_string(),
        download_url: "https://example.invalid/Codock-mock-windows-x64.zip".to_string(),
        asset_name: format!("Codock-v{}.{}.{}-windows-x64.zip", maj, min, pat + 1),
        sha256_url: None,
        size_bytes: 3_580_000,
    }
}

/// Parse `"v0.1.2"` or `"0.1.2"` (ignoring optional `-prerelease` suffix) into `(major, minor, patch)`.
pub fn parse_semver(raw: &str) -> Option<(u32, u32, u32)> {
    let clean = raw.trim().trim_start_matches(['v', 'V']);
    let core = clean.split(['-', '+']).next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u32>().ok()?;
    let minor = parts.next().unwrap_or("0").parse::<u32>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u32>().ok()?;
    Some((major, minor, patch))
}

/// Returns `true` strictly when `candidate` is a higher semver than `current`.
pub fn is_newer_version(current: &str, candidate: &str) -> bool {
    match (parse_semver(current), parse_semver(candidate)) {
        (Some(c), Some(n)) => n > c,
        _ => false,
    }
}

#[derive(Debug, Deserialize)]
struct GhRelease {
    tag_name: String,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<GhAsset>,
}

#[derive(Debug, Deserialize)]
struct GhAsset {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    size: u64,
}

/// Parse GitHub `/releases/latest` JSON and return `Some(UpdateInfo)` if newer than `current_ver`.
pub fn parse_github_release_json(json: &str, current_ver: &str) -> Result<Option<UpdateInfo>, String> {
    let rel: GhRelease =
        serde_json::from_str(json).map_err(|e| format!("Invalid release JSON: {e}"))?;
    if rel.draft || rel.prerelease {
        return Ok(None);
    }
    if !is_newer_version(current_ver, &rel.tag_name) {
        return Ok(None);
    }
    let zip_asset = rel
        .assets
        .iter()
        .find(|a| {
            let n = a.name.to_ascii_lowercase();
            n.ends_with(".zip") && (n.contains("windows") || n.contains("win") || n.contains("codock"))
        })
        .or_else(|| {
            rel.assets
                .iter()
                .find(|a| a.name.to_ascii_lowercase().ends_with(".zip"))
        })
        .ok_or_else(|| "Release has no Windows ZIP asset".to_string())?;

    let sha256_url = rel
        .assets
        .iter()
        .find(|a| a.name.to_ascii_lowercase().contains("sha256"))
        .map(|a| a.browser_download_url.clone());

    let clean_ver = rel.tag_name.trim().trim_start_matches(['v', 'V']).to_string();
    let notes = sanitize_release_notes(rel.body.as_deref().unwrap_or(""));

    Ok(Some(UpdateInfo {
        version: clean_ver,
        notes,
        download_url: zip_asset.browser_download_url.clone(),
        asset_name: zip_asset.name.clone(),
        sha256_url,
        size_bytes: zip_asset.size,
    }))
}

fn sanitize_release_notes(body: &str) -> String {
    let mut parts = Vec::new();
    for line in body.lines() {
        let trimmed = line
            .trim()
            .trim_start_matches(['#', '-', '*', '>', ' '])
            .trim();
        if trimmed.is_empty() || trimmed.starts_with("http") || trimmed.starts_with("SHA256") {
            continue;
        }
        let ascii: String = trimmed
            .chars()
            .filter(|c| c.is_ascii() && !c.is_ascii_control())
            .collect();
        if !ascii.is_empty() {
            parts.push(ascii);
        }
        if parts.len() >= 3 {
            break;
        }
    }
    if parts.is_empty() {
        "Improvements, cozy fixes & new content.".to_string()
    } else {
        parts.join(" | ")
    }
}

/// Extract the expected lowercase hex SHA-256 hash for `asset_name` from a standard `SHA256SUMS.txt`.
pub fn parse_sha256_for_asset(sums_txt: &str, asset_name: &str) -> Option<String> {
    let target = asset_name.to_ascii_lowercase();
    for line in sums_txt.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let mut iter = trimmed.split_whitespace();
        let hash = iter.next()?;
        let file = iter.next().unwrap_or("").trim_start_matches('*');
        if hash.len() == 64
            && hash.chars().all(|c| c.is_ascii_hexdigit())
            && (file.to_ascii_lowercase() == target || file.to_ascii_lowercase().ends_with(&target))
        {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

fn http_agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(8))
        .timeout_read(Duration::from_secs(60))
        .build()
}

fn fetch_latest_release(url: &str) -> Result<Option<UpdateInfo>, String> {
    let ua = format!("Codock/{}", CURRENT_VERSION);
    let resp = http_agent()
        .get(url)
        .set("User-Agent", &ua)
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("Network check failed: {e}"))?;
    let body = resp
        .into_string()
        .map_err(|e| format!("Failed to read release response: {e}"))?;
    parse_github_release_json(&body, CURRENT_VERSION)
}

fn download_and_stage_update(
    updates_dir: &Path,
    info: &UpdateInfo,
    ev_tx: &Sender<UpdateStatus>,
) -> Result<PathBuf, String> {
    fs::create_dir_all(updates_dir).map_err(|e| format!("Cannot create updates dir: {e}"))?;
    let zip_path = updates_dir.join(&info.asset_name);
    let staging_dir = updates_dir.join("staging");
    if staging_dir.exists() {
        let _ = fs::remove_dir_all(&staging_dir);
    }

    let ua = format!("Codock/{}", CURRENT_VERSION);
    let expected_sha = if let Some(sha_url) = &info.sha256_url {
        http_agent()
            .get(sha_url)
            .set("User-Agent", &ua)
            .call()
            .ok()
            .and_then(|r| r.into_string().ok())
            .and_then(|txt| parse_sha256_for_asset(&txt, &info.asset_name))
    } else {
        None
    };

    let resp = http_agent()
        .get(&info.download_url)
        .set("User-Agent", &ua)
        .call()
        .map_err(|e| format!("Download failed: {e}"))?;

    let total = resp
        .header("Content-Length")
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(info.size_bytes);

    let mut reader = resp.into_reader();
    let mut file =
        fs::File::create(&zip_path).map_err(|e| format!("Cannot create update file: {e}"))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 16 * 1024];
    let mut downloaded = 0u64;
    let mut last_report = 0u64;

    let _ = ev_tx.send(UpdateStatus::Downloading {
        version: info.version.clone(),
        downloaded: 0,
        total,
    });

    loop {
        let n = reader
            .read(&mut buf)
            .map_err(|e| format!("Stream read failed: {e}"))?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n])
            .map_err(|e| format!("Disk write failed: {e}"))?;
        hasher.update(&buf[..n]);
        downloaded += n as u64;
        if downloaded.saturating_sub(last_report) >= 64 * 1024 || (total > 0 && downloaded >= total) {
            last_report = downloaded;
            let _ = ev_tx.send(UpdateStatus::Downloading {
                version: info.version.clone(),
                downloaded,
                total,
            });
        }
    }
    drop(file);

    if let Some(expected) = expected_sha {
        let digest = hasher.finalize();
        let actual: String = digest.iter().map(|b| format!("{:02x}", b)).collect();
        if actual != expected {
            let _ = fs::remove_file(&zip_path);
            return Err("SHA-256 verification failed! Update aborted.".to_string());
        }
    }

    let _ = ev_tx.send(UpdateStatus::Extracting {
        version: info.version.clone(),
    });
    fs::create_dir_all(&staging_dir).map_err(|e| format!("Cannot create staging dir: {e}"))?;
    extract_zip_windows(&zip_path, &staging_dir)?;
    let _ = fs::remove_file(&zip_path);

    let payload_root = locate_staged_root(&staging_dir)
        .ok_or_else(|| "Staged update missing codock.exe".to_string())?;
    Ok(payload_root)
}

#[cfg(windows)]
fn extract_zip_windows(zip_path: &Path, dst_dir: &Path) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let z = zip_path.to_string_lossy().replace('\'', "''");
    let d = dst_dir.to_string_lossy().replace('\'', "''");
    let ps_cmd = format!(
        "Expand-Archive -LiteralPath '{}' -DestinationPath '{}' -Force",
        z, d
    );
    let status = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", &ps_cmd])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(|e| format!("Failed to run PowerShell extract: {e}"))?;
    if !status.success() {
        return Err("Failed to extract update ZIP archive".to_string());
    }
    Ok(())
}

#[cfg(not(windows))]
fn extract_zip_windows(_zip_path: &Path, _dst_dir: &Path) -> Result<(), String> {
    Err("Windows-only updater".to_string())
}

/// Locate the folder containing `codock.exe` inside `staging_dir` (handles flat or single-folder ZIPs).
pub fn locate_staged_root(staging_dir: &Path) -> Option<PathBuf> {
    if staging_dir.join("codock.exe").exists() {
        return Some(staging_dir.to_path_buf());
    }
    if let Ok(entries) = fs::read_dir(staging_dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() && p.join("codock.exe").exists() {
                return Some(p);
            }
        }
    }
    None
}

/// Build the Windows batch helper script that waits for the old process PID to exit,
/// swaps `codock.exe`, `assets/`, and `data/` with automatic rollback safety, and relaunches Codock.
pub fn build_apply_update_script(
    staging_root: &Path,
    install_dir: &Path,
    pid: u32,
) -> String {
    let stg = staging_root.to_string_lossy();
    let dst = install_dir.to_string_lossy();
    format!(
        "@echo off\r\n\
setlocal\r\n\
set \"PID={pid}\"\r\n\
set \"STG={stg}\"\r\n\
set \"DST={dst}\"\r\n\
for /L %%I in (1,1,30) do (\r\n\
  tasklist /FI \"PID eq %PID%\" 2>NUL | find \"%PID%\" >NUL\r\n\
  if errorlevel 1 goto :apply\r\n\
  ping -n 2 127.0.0.1 >NUL\r\n\
)\r\n\
:apply\r\n\
if exist \"%DST%\\codock.exe\" copy /Y \"%DST%\\codock.exe\" \"%DST%\\codock.exe.bak\" >NUL\r\n\
copy /Y \"%STG%\\codock.exe\" \"%DST%\\codock.exe\" >NUL\r\n\
if errorlevel 1 (\r\n\
  if exist \"%DST%\\codock.exe.bak\" copy /Y \"%DST%\\codock.exe.bak\" \"%DST%\\codock.exe\" >NUL\r\n\
  goto :launch\r\n\
)\r\n\
if exist \"%STG%\\assets\" xcopy /E /I /Y /Q \"%STG%\\assets\\*\" \"%DST%\\assets\\\" >NUL\r\n\
if exist \"%STG%\\data\" xcopy /E /I /Y /Q \"%STG%\\data\\*\" \"%DST%\\data\\\" >NUL\r\n\
if exist \"%DST%\\codock.exe.bak\" del /F /Q \"%DST%\\codock.exe.bak\" >NUL\r\n\
rmdir /S /Q \"%STG%\" >NUL 2>&1\r\n\
:launch\r\n\
start \"\" \"%DST%\\codock.exe\"\r\n\
del /F /Q \"%~f0\" >NUL 2>&1\r\n"
    )
}

/// Write & spawn the detached Windows updater helper script, then caller should exit cleanly.
#[cfg(windows)]
pub fn launch_staged_update_and_prepare_exit(
    updates_dir: &Path,
    staging_root: &Path,
) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    const DETACHED_PROCESS: u32 = 0x0000_0008;

    let exe_path =
        std::env::current_exe().map_err(|e| format!("Cannot resolve current exe: {e}"))?;
    let install_dir = exe_path
        .parent()
        .ok_or_else(|| "Cannot resolve install directory".to_string())?;
    if !staging_root.join("codock.exe").exists() {
        return Err("Staged update files not found".to_string());
    }

    fs::create_dir_all(updates_dir).map_err(|e| format!("Cannot access updates dir: {e}"))?;
    let script_path = updates_dir.join("apply_update.cmd");
    let script = build_apply_update_script(staging_root, install_dir, std::process::id());
    fs::write(&script_path, script).map_err(|e| format!("Cannot write updater script: {e}"))?;

    std::process::Command::new("cmd.exe")
        .args(["/C", &script_path.to_string_lossy()])
        .creation_flags(CREATE_NO_WINDOW | DETACHED_PROCESS)
        .spawn()
        .map_err(|e| format!("Failed to spawn updater helper: {e}"))?;
    Ok(())
}

#[cfg(not(windows))]
pub fn launch_staged_update_and_prepare_exit(
    _updates_dir: &Path,
    _staging_root: &Path,
) -> Result<(), String> {
    Err("Windows-only updater".to_string())
}
