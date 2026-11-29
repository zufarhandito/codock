# Feature 23 — Release Pipeline, Embedded Si Kodock App Icon & One-Click Auto-Updater

> **Status:** Complete & Visually QA'd  
> **Primary Modules:** `src/updater/mod.rs`, `scripts/make_app_icon.py`, `build.rs`, `assets/app_icon.ico`, `scripts/package_release.ps1`, `.github/workflows/release.yml`, `.agents/skills/riliskan/SKILL.md`, `src/core/state.rs`, `src/renderer/ui.rs`, `src/platform/windows.rs`, `src/main.rs`

---

## 1. Overview & User Value

Prepares **Codock** for public `v0.1.0` distribution on GitHub Releases (`zufarhandito/codock`) with a zero-stress, one-click in-app auto-updater and a handcrafted pixel-art application icon:

- **Si Kodock Pixel-Art Windows App Icon (`assets/app_icon.ico` + `build.rs`):** Multi-resolution (`16`, `32`, `48`, `64`, `128`, `256`) `Cozy Riverbank 24` ICO embedded directly into `codock.exe` via Windows SDK `rc.exe` with auto-synced `Cargo.toml` version metadata.
- **Pure-Rust Background Auto-Updater (`src/updater/mod.rs`):** Checks `https://api.github.com/repos/zufarhandito/codock/releases/latest` silently on startup (~3s delay) and on-demand via `SETUP -> v0.1.0 [UPD]`, using existing `ureq` + `sha2` crates (zero `tokio`, zero extra crates).
- **Cozy User-Controlled Update Flow:**
  1. **Prompt (`[UPDATE NOW]` / `[MAYBE LATER]`):** Displays version delta (`v0.1.0 -> v0.1.1`), package size, and release notes inside a cozy parchment modal (suppressed during Meeting Stealth; accessible anytime via the glowing `UPD` button in `SETUP`).
  2. **Live Progress Bar + SHA-256 Verification:** Streams the portable ZIP in 16 KB chunks to `%APPDATA%\codock\codock\updates\`, updates a crisp pixel progress bar (`0%..100%`, MB readout), verifies `SHA256SUMS.txt`, and extracts to `staging/`.
  3. **Safe One-Click Restart (`[RESTART NOW]`):** Atomically flushes `save_data.json`, spawns a hidden detached `apply_update.cmd` that waits for the old PID to exit, swaps `codock.exe` + `assets/` + `data/` with `.bak` rollback safety, and relaunches the new version automatically — never touching `%APPDATA%\codock\codock\save_data.json`.
- **Automated Release Workflow (`"riliskan"`):** Includes `scripts/package_release.ps1`, `.github/workflows/release.yml`, `CHANGELOG.md`, `README.md`, and the `.agents/skills/riliskan/SKILL.md` playbook so pushing any `v*` tag automatically builds, tests, packages, and publishes the GitHub Release to all users.

---

## 2. Automated Tests & Visual QA

- **51/51 Unit Tests Passing, 0 Warnings:**
  - New test #51: `test_feature23_auto_updater_semver_sha256_script_and_ui_hard_alpha` (semver parsing/comparison, GitHub Releases JSON parsing, `SHA256SUMS.txt` hash matching, `apply_update.cmd` rollback & relaunch script generation, and strict hard binary alpha `0`/`255` across `Available`, `Downloading`, and `ReadyToRestart` modal states).
- **Verified Visual Previews:**
  - `preview/app_icon_preview.png`
  - `preview/rust_update_available_2x.png`
  - `preview/rust_update_progress_2x.png`
  - `preview/rust_update_ready_2x.png`
