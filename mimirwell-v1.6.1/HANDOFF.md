# MimirWell — Version `v1.6.1` Handoff & Context

## 1. Current State (`v1.6.1` — Windows Desktop Support & Cross-Platform Release)

* **Status:** Bumped from `v1.6.0` to `v1.6.1` and implemented cross-platform Windows build, storage, process, icon, and installer support while keeping full Linux/offline parity.
* **Verification (All Observed Clean After Final Code Edits):**
  * `cargo test --workspace`: **37 tests passed, 0 failed** (`2` in `mimirwell-ai`, `25` in `mimirwell-core` lib including `platform_tests::default_paths_and_background_command_work`, `2` in `core_tests`, `4` in `mimirwell-market`, `4` in `mimirwell-planner`).
  * `npm --prefix ui run build`: `tsc && vite build` (`53` modules transformed) compiled cleanly (`dist/assets/index-Dx__IF8H.js`, `dist/assets/index-C7uzvAWG.css`) with zero TypeScript errors.
  * `cargo build --release -p mimirwell-cli`: compiled cleanly in release profile (`55.18s`), and `./target/release/mimirwell-cli --db /tmp/mw_v161_smoke.db --run-screener --digest` executed cleanly.
* **Cross-Platform Database Path (`mimirwell_core::default_data_dir()`):**
  * **Windows:** `%LOCALAPPDATA%\mimirwell\mimirwell.db` (fallback `%APPDATA%` / `%USERPROFILE%\AppData\Local\mimirwell`; receipts in `%LOCALAPPDATA%\mimirwell\receipts\`).
  * **macOS:** `$HOME/Library/Application Support/mimirwell/mimirwell.db`.
  * **Linux:** `$XDG_DATA_HOME/mimirwell/mimirwell.db` or `$HOME/.local/share/mimirwell/mimirwell.db`.
* **Schema & Dependencies:** `PRAGMA user_version = 22;` (unchanged from `v1.6.0`); 100% pure-Rust workspace (`bundled` SQLite3 via `rusqlite`, `ring`, `sha2`, `subtle`, `flate2`) with zero C system DLL requirements on Windows.

---

## 2. Implemented in `v1.6.1`

### Cross-Platform Windows Data Paths & Process Handling (`mimirwell-core`, `mimirwell-cli`, `src-tauri`)
* **Centralized Data Directory (`crates/mimirwell-core/src/lib.rs`):** Added `default_data_dir()`, `default_db_path()`, and `default_receipts_dir()`, eliminating 8 hardcoded `$HOME/.local/share/mimirwell` path lookups across `db.rs` (`.vault.key`, private staging, receipt backup/restore), `mimirwell-cli/src/main.rs`, and `src-tauri/src/lib.rs` (`default_db_path` and `attach_receipt`).
* **Windows Console Window Suppression (`configure_background_command`):** Added `#[cfg(windows)]` `CREATE_NO_WINDOW` (`0x0800_0000`) flags on `std::process::Command` helper invocations (`pdftotext`, `tesseract`) inside `crates/mimirwell-core/src/io_ofx_csv.rs` and `src-tauri/src/lib.rs` so GUI Windows runs never flash background console windows.
* **Cross-Platform Tar Path Sanitization (`db.rs`):** Hardened `unpack_receipts_tar_gz` to split on both `/` and `\` and strip `:` / `..` / `.` segments so receipt archives move cleanly between Windows and Linux without path traversal.

### Windows Icon, Bundling Config & Build Automation
* **Multi-Resolution Windows Icon (`src-tauri/icons/icon.ico`):** Generated `icon.ico` (`86,435` bytes, 5 RGBA sizes: `16x16`, `32x32`, `48x48`, `128x128`, `256x256`) and registered it in `src-tauri/tauri.conf.json`.
* **Tauri Cross-Platform Bundle Config (`src-tauri/tauri.conf.json`):** Bumped version to `"1.6.1"`, switched `bundle.targets` to `"all"` (builds `deb`/`rpm`/`appimage` on Linux and `nsis`/`msi` on Windows), and configured `bundle.windows.nsis.installMode: "currentUser"`.
* **Build Scripts, CI Workflow & Documentation:**
  * [`build_windows.ps1`](build_windows.ps1): Native Windows PowerShell script running `cargo test --workspace`, CLI release build (`target\release\mimirwell-cli.exe`), Vite UI build, and `cargo tauri build --targets nsis,msi` (`target\release\bundle\{nsis,msi}\`).
  * [`build_windows_cross.sh`](build_windows_cross.sh): Linux cross-compile helper targeting `x86_64-pc-windows-msvc` via `cargo-xwin` + `makensis` (checks local prerequisites before running).
  * [`.github/workflows/build.yml`](.github/workflows/build.yml): Matrix CI workflow for Ubuntu 24.04 (`ubuntu-24.04`) and Windows (`windows-latest`) installers.
  * Updated [`BUILD_AND_RUN.md`](BUILD_AND_RUN.md), [`README.md`](README.md), root [`../README.md`](../README.md), and root [`../AGENTS.md`](../AGENTS.md) active version pointer (`mimirwell-v1.6.1/`) plus fallback `appVersion` default (`1.6.1`) in `ui/src/App.tsx`.

---

## 3. Verification & Next Actions

* **Windows Build Status on `ai` Linux Host:** Host `ai` currently only has `x86_64-unknown-linux-gnu` installed (`x86_64-pc-windows-msvc`, `cargo-xwin`, `lld`/`llvm`, and `makensis` are not installed on `ai`). To emit Windows installers:
  1. **Native Windows 10/11:** Install Visual Studio Build Tools 2022 (`Desktop development with C++` + Windows SDK), Rust `x86_64-pc-windows-msvc`, and Node.js 20+, then run `.\build_windows.ps1` inside `mimirwell-v1.6.1\`.
  2. **GitHub Actions:** Trigger `.github/workflows/build.yml` (`windows-latest` job).
  3. **Linux Cross-Compile on `ai`:** Install `rustup target add x86_64-pc-windows-msvc`, `cargo install --locked cargo-xwin`, and `sudo apt-get install -y nsis lld llvm clang`, then run `./build_windows_cross.sh`.
* **Linux Build:** Run `./build_v1.sh` inside `mimirwell-v1.6.1/` to generate `.deb` / `.rpm` / `.AppImage` bundles.

---

## 4. Build Host & Drive Sync
* **Google Drive Mount (`ai`):** Mounted locally at `/home/greg/GoogleDrive`. Release handoff docs (`HANDOFF.md`, `AGENTS.md`, `README.md`, `ROOT_AGENTS.md`) synced directly to `/home/greg/GoogleDrive/mimirwell/v1.6.1/`.
