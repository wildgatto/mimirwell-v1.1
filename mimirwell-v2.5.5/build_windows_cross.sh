#!/usr/bin/env bash
set -euo pipefail

export PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$PATH"

echo "==> MimirWell Windows Cross-Compile Helper (Linux -> x86_64-pc-windows-msvc)"

for tool in cargo-xwin makensis; do
  if ! command -v "$tool" >/dev/null 2>&1; then
    echo "ERROR: Required tool '$tool' is not installed on this host."
    echo "To enable Windows NSIS cross-compilation on Ubuntu/Debian:"
    echo "  rustup target add x86_64-pc-windows-msvc"
    echo "  cargo install --locked cargo-xwin"
    echo "  sudo apt-get update && sudo apt-get install -y nsis lld llvm clang"
    echo "Or run .\\build_windows.ps1 directly on a Windows 10/11 build machine."
    exit 1
  fi
done

echo "==> 1. Checking x86_64-pc-windows-msvc rustup target..."
if ! rustup target list --installed | grep -q '^x86_64-pc-windows-msvc$'; then
  echo "ERROR: Run 'rustup target add x86_64-pc-windows-msvc' first."
  exit 1
fi

echo "==> 2. Cross-compiling headless CLI (mimirwell-cli.exe)..."
cargo xwin build --release --target x86_64-pc-windows-msvc -p mimirwell-cli

echo "==> 3. Building Vite UI..."
npm --prefix ui run build

echo "==> 4. Building Windows NSIS installer via cargo-xwin..."
cargo tauri build --runner cargo-xwin --target x86_64-pc-windows-msvc --bundles nsis

echo "==> Done! Artifacts:"
echo "  CLI:  target/x86_64-pc-windows-msvc/release/mimirwell-cli.exe"
echo "  NSIS: target/x86_64-pc-windows-msvc/release/bundle/nsis/"
