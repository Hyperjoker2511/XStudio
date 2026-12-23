$ErrorActionPreference = "Stop"

Write-Host "=== Building XStudio for Windows ===" -ForegroundColor Cyan

Write-Host "1. Installing UI dependencies & building frontend..." -ForegroundColor Yellow
npm --prefix ui install
npm --prefix ui run build

Write-Host "2. Running Rust workspace tests..." -ForegroundColor Yellow
cargo test --workspace

Write-Host "3. Building Tauri desktop binary (release)..." -ForegroundColor Yellow
if (Get-Command cargo-tauri -ErrorAction SilentlyContinue) {
    cargo tauri build --config src-tauri/tauri.conf.json
} else {
    Write-Host "tauri-cli not found; building release executable directly via cargo..." -ForegroundColor DarkYellow
    cargo build --release --manifest-path src-tauri/Cargo.toml
    Write-Host "Executable ready at: src-tauri\target\release\aniyomi-studio-app.exe" -ForegroundColor Green
}
