#!/usr/bin/env bash
set -euo pipefail

# Idempotent provisioning script for the Proxmox Linux QA VM (Ubuntu/Debian or Fedora).
# Installs Tauri 2 build dependencies, WebKitGTK, headless Xvfb/D-Bus, sccache, tauri-driver,
# and python3-requests, then verifies all required binaries resolve.

echo "=== Provisioning Proxmox Linux QA VM ==="

if command -v apt-get >/dev/null 2>&1; then
  echo "[1/4] Installing Ubuntu/Debian system packages..."
  sudo apt-get update
  WEBKIT_DRIVER_PKG="webkitgtk-webdriver"
  if ! apt-cache show "$WEBKIT_DRIVER_PKG" >/dev/null 2>&1; then
    WEBKIT_DRIVER_PKG="webkit2gtk-driver"
  fi
  sudo apt-get install -y \
    build-essential curl wget file libssl-dev libgtk-3-dev \
    libayatana-appindicator3-dev librsvg2-dev libwebkit2gtk-4.1-dev \
    "$WEBKIT_DRIVER_PKG" xvfb dbus-x11 sccache python3-requests qemu-guest-agent
elif command -v dnf >/dev/null 2>&1; then
  echo "[1/4] Installing Fedora system packages..."
  sudo dnf install -y \
    webkit2gtk4.1-devel openssl-devel curl wget file \
    libappindicator-gtk3-devel librsvg2-devel \
    webkit2gtk4.1-driver xorg-x11-server-Xvfb dbus-x11 sccache python3-requests qemu-guest-agent
else
  echo "ERROR: Unsupported package manager (expected apt-get or dnf)." >&2
  exit 1
fi

echo "[2/4] Ensuring Rust toolchain is installed..."
if ! command -v cargo >/dev/null 2>&1; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
fi
# shellcheck source=/dev/null
source "$HOME/.cargo/env"

echo "[3/4] Ensuring tauri-driver is installed..."
if ! command -v tauri-driver >/dev/null 2>&1; then
  cargo install tauri-driver --locked
else
  echo "tauri-driver already installed: $(command -v tauri-driver)"
fi

echo "[4/4] Configuring sccache in ~/.bashrc..."
if ! grep -q 'export RUSTC_WRAPPER=sccache' "$HOME/.bashrc" 2>/dev/null; then
  echo 'export RUSTC_WRAPPER=sccache' >> "$HOME/.bashrc"
fi
export RUSTC_WRAPPER=sccache

echo "=== Phase 1 Verification ==="
which tauri-driver WebKitWebDriver xvfb-run sccache
echo "All required QA VM binaries resolved successfully."
