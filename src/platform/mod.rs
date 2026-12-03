pub mod startup;
#[cfg(windows)]
pub mod tray;
#[cfg(windows)]
pub mod windows;

use crate::assets::AssetBank;
use crate::core::state::GameState;
use crate::net::NetHandle;
use crate::sync::SyncHandle;
use crate::updater::UpdateHandle;
use std::path::PathBuf;

pub fn copy_text_to_clipboard(text: &str) -> bool {
    #[cfg(windows)]
    {
        windows::copy_text_to_clipboard(text)
    }
    #[cfg(not(windows))]
    {
        let _ = text;
        false
    }
}

pub fn run_app(
    state: GameState,
    assets: AssetBank,
    save_path: PathBuf,
    sync: SyncHandle,
    updater: UpdateHandle,
    net: NetHandle,
) -> Result<(), String> {
    #[cfg(windows)]
    {
        windows::run_windows_app(state, assets, save_path, sync, updater, net)
    }
    #[cfg(not(windows))]
    {
        let _ = (state, assets, save_path, sync, updater, net);
        Err("Non-Windows platform windowing backend is scheduled after Windows MVP.".to_string())
    }
}
