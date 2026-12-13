# MimirWell v1.6.1 Windows Build Script (PowerShell)
# Prerequisites on Windows:
#   1. Visual Studio Build Tools 2022 (Desktop development with C++ + Windows 10/11 SDK)
#   2. Rust toolchain (rustup default stable-x86_64-pc-windows-msvc)
#   3. Node.js 20+ (with npm)
#   4. NSIS 3.x and/or WiX Toolset (auto-fetched by Tauri CLI on first `cargo tauri build` if missing)

$ErrorActionPreference = "Stop"

Write-Host "==> 1. Running Rust workspace tests..." -ForegroundColor Cyan
cargo test --workspace

Write-Host "==> 2. Building headless CLI (mimirwell-cli.exe)..." -ForegroundColor Cyan
cargo build --release -p mimirwell-cli

Write-Host "==> 3. Installing frontend dependencies & building Vite UI..." -ForegroundColor Cyan
Push-Location ui
if (Test-Path node_modules) {
    Write-Host "    (Reusing existing ui\node_modules)"
} else {
    npm install
}
npm run build
Pop-Location

Write-Host "==> 4. Building Tauri 2 Windows installers (NSIS .exe & MSI)..." -ForegroundColor Cyan
cargo tauri build --targets nsis,msi

Write-Host "==> Done! Windows artifacts:" -ForegroundColor Green
Write-Host "    CLI:       target\release\mimirwell-cli.exe"
Write-Host "    App EXE:   target\release\mimirwell.exe"
Write-Host "    NSIS:      target\release\bundle\nsis\"
Write-Host "    MSI:       target\release\bundle\msi\"
