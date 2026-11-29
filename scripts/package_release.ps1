<#
.SYNOPSIS
    Packages a portable Windows x64 release of Codock (`dist/Codock-vX.Y.Z-windows-x64.zip`)
    and computes `dist/SHA256SUMS.txt` for verified in-app auto-updates.
#>
param(
    [string]$Version = ""
)

$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $PSScriptRoot

if ([string]::IsNullOrWhiteSpace($Version)) {
    $cargoToml = Get-Content (Join-Path $Root "Cargo.toml") -Raw
    if ($cargoToml -match '(?m)^version\s*=\s*"([^"]+)"') {
        $Version = $Matches[1]
    } else {
        throw "Could not parse version from Cargo.toml"
    }
}

$exePath = Join-Path $Root "target\release\codock.exe"
if (-not (Test-Path $exePath)) {
    throw "Release binary not found at $exePath. Run 'cargo build --release' first."
}

$distDir = Join-Path $Root "dist"
$stageDir = Join-Path $distDir "Codock"
$zipName = "Codock-v$Version-windows-x64.zip"
$zipPath = Join-Path $distDir $zipName
$shaPath = Join-Path $distDir "SHA256SUMS.txt"

if (Test-Path $stageDir) { Remove-Item $stageDir -Recurse -Force }
if (Test-Path $zipPath) { Remove-Item $zipPath -Force }
New-Item -ItemType Directory -Path $stageDir -Force | Out-Null

# 1. Copy binary + required runtime assets & data (never includes local save or config secrets!)
Copy-Item $exePath (Join-Path $stageDir "codock.exe")
Copy-Item (Join-Path $Root "assets") (Join-Path $stageDir "assets") -Recurse
Copy-Item (Join-Path $Root "data") (Join-Path $stageDir "data") -Recurse

# Remove non-runtime build script artifacts from packaged assets/
$rcInStage = Join-Path $stageDir "assets\codock.rc"
if (Test-Path $rcInStage) { Remove-Item $rcInStage -Force }

# 2. Add a friendly quick-start README.txt inside the portable ZIP
$readmeTxt = @"
============================================================
  CODOCK v$Version — Cozy Pixel-Art Fishing & Focus Companion
============================================================

QUICK START:
1. Extract this entire folder anywhere you like (e.g., Desktop or C:\Games\Codock).
2. Double-click codock.exe!
3. Drag Codock near any screen edge (Top, Bottom, Left, Right) to magnetically dock it,
   or click the diorama to open the dashboard.

AUTO-UPDATES & SAVE DATA:
- Your save data is stored safely in %APPDATA%\codock\codock\save_data.json
  (separate from this folder, so updates never overwrite your fish or progress!).
- Codock automatically checks GitHub Releases for new updates and lets you
  download & restart with one click whenever you're ready.

SHORTCUTS (Expanded Dashboard):
- 1..5   Switch tabs (Focus, World, Bag, Shop, Setup)
- Space  Start / Pause Focus Timer
- M      Quick Mute / Unmute Cozy Audio
- Esc    Close modal / Minimize to Diorama
- Scroll Mouse wheel scrolls lists, pages, and weekly stats

Happy focusing & cozy fishing!
https://github.com/zufarhandito/codock
"@
Set-Content -Path (Join-Path $stageDir "README.txt") -Value $readmeTxt -Encoding UTF8

# 3. Compress to portable ZIP & write SHA256SUMS.txt
Compress-Archive -Path $stageDir -DestinationPath $zipPath -CompressionLevel Optimal
$hash = (Get-FileHash -Path $zipPath -Algorithm SHA256).Hash.ToLowerInvariant()
Set-Content -Path $shaPath -Value "$hash  $zipName" -Encoding Ascii

# Clean temporary staging dir so dist/ holds only final artifacts
Remove-Item $stageDir -Recurse -Force

$mb = [Math]::Round((Get-Item $zipPath).Length / 1MB, 2)
Write-Host "Packaged: $zipPath ($mb MB)"
Write-Host "SHA-256 : $hash"
