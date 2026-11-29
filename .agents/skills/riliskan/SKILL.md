---
name: riliskan
description: Release a new version of Codock to GitHub Releases so all users receive the in-app auto-update notification. Trigger whenever the user says "riliskan", "release", or asks to publish a new Codock release.
---

# Codock Release Playbook ("riliskan")

Follow these exact steps whenever the user asks to release Codock (e.g. `"riliskan"`, `"riliskan v0.1.1"`, `"riliskan patch/minor"`):

## 1. Determine Target Version
- Read current `version` from `Cargo.toml`.
- If the user did not specify a version:
  - If tag `v<current>` does NOT exist yet (`git tag -l "v<current>"` is empty), release `v<current>` (e.g. `v0.1.0`).
  - Otherwise, bump patch (`0.1.0` -> `0.1.1`) unless the user asked for a minor/major release.

## 2. Bump Version & Update Release Notes
1. Update `version = "X.Y.Z"` in `Cargo.toml` (note: `build.rs` automatically syncs Windows `FILEVERSION`/`PRODUCTVERSION` from `Cargo.toml`, and `src/updater/mod.rs` reads `env!("CARGO_PKG_VERSION")`).
2. Add a crisp user-facing entry at the top of `CHANGELOG.md` under `## [X.Y.Z] - YYYY-MM-DD` (keep lines concise — the first 3 bullet points appear inside Codock's in-app Update Notification modal!).
3. Update `PROJECT_CONTEXT.md` if new features were added since the last release.

## 3. Mandatory Verification Gate (Local Toolchain)
Stop any running `codock.exe`, activate the read-only local Rust + MSVC toolchain (`D:\projects\bpdf\.tools`), and run:
```powershell
Stop-Process -Name codock -Force -ErrorAction SilentlyContinue
Start-Sleep -Milliseconds 300
$tools = "D:\projects\bpdf\.tools"
$msvc = "$tools\vs2022\VC\Tools\MSVC\14.44.35207"
$sdk = "$tools\windows-sdk"
$sdkVer = "10.0.26100.0"
$env:CARGO_HOME = "$tools\cargo"
$env:RUSTUP_HOME = "$tools\rustup"
$env:PATH = "$tools\cargo\bin;$msvc\bin\Hostx64\x64;$sdk\bin\$sdkVer\x64;$env:PATH"
$env:LIB = "$msvc\lib\x64;$sdk\Lib\$sdkVer\um\x64;$sdk\Lib\$sdkVer\ucrt\x64"
$env:INCLUDE = "$msvc\include;$sdk\Include\$sdkVer\um;$sdk\Include\$sdkVer\ucrt;$sdk\Include\$sdkVer\shared"

cargo test; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cargo build --release; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
powershell -ExecutionPolicy Bypass -File .\scripts\package_release.ps1 -Version "X.Y.Z"
```
Confirm:
- All unit tests pass with **0 warnings**.
- `cargo build --release` passes with **0 warnings**.
- `dist/Codock-vX.Y.Z-windows-x64.zip` and `dist/SHA256SUMS.txt` are created cleanly.

## 4. Commit, Tag & Push (Triggers GitHub Actions Auto-Release)
```powershell
git add -A
git commit -m "Release vX.Y.Z"
git tag -a "vX.Y.Z" -m "Release vX.Y.Z"
git push origin main --tags
```
- Pushing tag `vX.Y.Z` automatically triggers `.github/workflows/release.yml` on GitHub (`windows-latest`), which runs `cargo test`, `cargo build --release`, packages `Codock-vX.Y.Z-windows-x64.zip` + `SHA256SUMS.txt`, and publishes the GitHub Release.
- As soon as the GitHub Release is live, every running Codock instance automatically detects `vX.Y.Z`, notifies the user (`[UPDATE NOW]` / `[MAYBE LATER]`), shows a real-time download progress bar, verifies SHA-256, and restarts cleanly into the new version!

## 5. Report Back to User
Report:
- Released version & git tag (`vX.Y.Z`)
- Local ZIP path + SHA-256 checksum
- GitHub Releases URL (`https://github.com/zufarhandito/codock/releases/tag/vX.Y.Z`) and Actions URL (`https://github.com/zufarhandito/codock/actions`)
