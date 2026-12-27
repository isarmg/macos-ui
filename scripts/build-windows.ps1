# One-click Windows 11 Release .exe builder for macos-ui
# Prerequisites on Windows 11:
#   1. Rust (rustup, x86_64-pc-windows-msvc)
#   2. Visual Studio Build Tools with "Desktop development with C++" + Windows 11 SDK (provides fxc.exe)
#
# Usage (PowerShell):
#   powershell -ExecutionPolicy Bypass -File .\scripts\build-windows.ps1

$ErrorActionPreference = "Stop"
$RepoRoot = Resolve-Path (Join-Path $PSScriptRoot "..")
Set-Location $RepoRoot

Write-Host "==> Checking Rust toolchain..." -ForegroundColor Cyan
cargo --version
rustc --version

# Auto-locate fxc.exe from Windows 10/11 Kits if GPUI_FXC_PATH is not set
if (-not $env:GPUI_FXC_PATH) {
    $kitsRoot = "${env:ProgramFiles(x86)}\Windows Kits\10\bin"
    if (Test-Path $kitsRoot) {
        $fxc = Get-ChildItem -Path $kitsRoot -Recurse -Filter "fxc.exe" -ErrorAction SilentlyContinue |
            Where-Object { $_.FullName -match "\\x64\\fxc\.exe$" } |
            Sort-Object FullName -Descending |
            Select-Object -First 1
        if ($fxc) {
            $env:GPUI_FXC_PATH = $fxc.FullName
            Write-Host "==> Found Windows SDK HLSL compiler: $($env:GPUI_FXC_PATH)" -ForegroundColor Green
        }
    }
}

Write-Host "==> Building Release Windows 11 binaries (gallery + desktop)..." -ForegroundColor Cyan
cargo build --release --locked -p gallery -p desktop
if ($LASTEXITCODE -ne 0) {
    throw "Cargo build failed (exit code $LASTEXITCODE). No binaries were copied."
}

$DistDir = Join-Path $RepoRoot "dist"
New-Item -ItemType Directory -Force -Path $DistDir | Out-Null

Copy-Item -Force (Join-Path $RepoRoot "target\release\gallery.exe") (Join-Path $DistDir "macos-ui-gallery.exe")
Copy-Item -Force (Join-Path $RepoRoot "target\release\desktop.exe") (Join-Path $DistDir "macos-ui-desktop.exe")

# Bundle Apple fonts alongside the standalone Windows 11 EXEs when present in assets/fonts/
$FontsSrc = Join-Path $RepoRoot "assets\fonts"
if (Test-Path $FontsSrc) {
    $FontsDst = Join-Path $DistDir "assets\fonts"
    New-Item -ItemType Directory -Force -Path $FontsDst | Out-Null
    Get-ChildItem -Path $FontsSrc -File | Where-Object { $_.Extension -match '^\.(otf|ttf|ttc)$' } | ForEach-Object {
        Copy-Item -Force $_.FullName (Join-Path $FontsDst $_.Name)
    }
}

Write-Host ""
Write-Host "Build succeeded! Standalone Windows 11 executables:" -ForegroundColor Green
Write-Host "  - $(Join-Path $DistDir 'macos-ui-gallery.exe')"
Write-Host "  - $(Join-Path $DistDir 'macos-ui-desktop.exe')"
