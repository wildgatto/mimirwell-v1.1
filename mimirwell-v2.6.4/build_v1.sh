#!/usr/bin/env bash
set -euo pipefail

echo "==> 1. Running Rust workspace tests..."
cargo test --workspace

echo "==> 2. Building headless CLI (mimirwell-cli)..."
cargo build --release -p mimirwell-cli

echo "==> 3. Installing frontend dependencies & building Vite UI..."
npm --prefix ui install
npm --prefix ui run build

echo "==> 4. Building Tauri 2 desktop bundles (.deb, .rpm, .AppImage)..."
APPIMAGE_EXTRACT_AND_RUN=1 cargo tauri build --config '{"build":{"beforeBuildCommand":""}}'

echo "==> Done! Artifacts:"
echo "  CLI:     target/release/mimirwell-cli"
echo "  Bundles: target/release/bundle/{deb,rpm,appimage}/"
