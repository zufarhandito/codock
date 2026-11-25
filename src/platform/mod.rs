#[cfg(windows)]
pub mod tray;
#[cfg(windows)]
pub mod windows;

use crate::assets::AssetBank;
use crate::core::state::GameState;
use crate::sync::SyncHandle;
use std::path::PathBuf;

pub fn run_app(
    state: GameState,
    assets: AssetBank,
    save_path: PathBuf,
    sync: SyncHandle,
) -> Result<(), String> {
    #[cfg(windows)]
    {
        windows::run_windows_app(state, assets, save_path, sync)
    }
    #[cfg(not(windows))]
    {
        let _ = (state, assets, save_path, sync);
        Err("Non-Windows platform windowing backend is scheduled after Windows MVP.".to_string())
    }
}
