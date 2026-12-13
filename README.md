# MimirWell

**MimirWell** is an offline-first, local SQLite personal finance, double-entry accounting, portfolio analytics, tax-lot optimization, retirement planning, and AI CFO wealth workspace built with **Rust**, **Tauri 2**, **React**, **TypeScript**, and **SQLite**.

## Active Release

* **Current / Latest:** [`mimirwell-v1.6.1/`](mimirwell-v1.6.1/README.md) — Windows Desktop & Cross-Platform Support, Sovereign Security, Full Tax/Form 8949, Market Risk/Benchmark, 50-State Retirement & Roth Ladder, Tool-Calling AI CFO, 5-Theme Studio & Modular 6-Hub UI.
* **Archived Versions (Read-Only):** `mimirwell-v1.1.0/` through `mimirwell-v1.6.0/`.

## Local Data Paths

* **Windows:** `%LOCALAPPDATA%\mimirwell\mimirwell.db` (`%APPDATA%` / `%USERPROFILE%\AppData\Local\mimirwell` fallbacks; receipts stored under `%LOCALAPPDATA%\mimirwell\receipts\`).
* **Linux:** `$XDG_DATA_HOME/mimirwell/mimirwell.db` or `~/.local/share/mimirwell/mimirwell.db`.
* **macOS:** `~/Library/Application Support/mimirwell/mimirwell.db`.

## Build & Verification

### Linux (`.deb`, `.rpm`, `.AppImage` + CLI)
```bash
cd mimirwell-v1.6.1
cargo test --workspace
npm --prefix ui run build
cargo build --release -p mimirwell-cli
APPIMAGE_EXTRACT_AND_RUN=1 cargo tauri build   # or ./build_v1.sh
```

### Windows 10/11 (`.exe` NSIS & `.msi` + CLI)
Prerequisites: Visual Studio Build Tools 2022 (`Desktop development with C++` + Windows 10/11 SDK), Rust (`x86_64-pc-windows-msvc`), Node.js 20+, and Microsoft Edge WebView2 Runtime (preinstalled on Windows 11).
```powershell
cd mimirwell-v1.6.1
.\build_windows.ps1
```
Outputs are written to `target\release\mimirwell.exe`, `target\release\mimirwell-cli.exe`, `target\release\bundle\nsis\`, and `target\release\bundle\msi\`.

### Cross-Compile Windows from Linux & CI
* **Linux -> Windows (`build_windows_cross.sh`):** Install `rustup target add x86_64-pc-windows-msvc`, `cargo install --locked cargo-xwin`, and `nsis lld llvm clang`, then run `./build_windows_cross.sh` (Note: the `ai` Linux server currently only has `x86_64-unknown-linux-gnu` installed).
* **GitHub Actions:** [`mimirwell-v1.6.1/.github/workflows/build.yml`](mimirwell-v1.6.1/.github/workflows/build.yml) builds both `ubuntu-24.04` and `windows-latest` targets.

## Documentation & Handoff

* [mimirwell-v1.6.1/AGENTS.md](mimirwell-v1.6.1/AGENTS.md) — Development rules and verification checklist
* [mimirwell-v1.6.1/HANDOFF.md](mimirwell-v1.6.1/HANDOFF.md) — Current release status, schema (`v22`), and Windows/Linux handoff notes
* [mimirwell-v1.6.1/BUILD_AND_RUN.md](mimirwell-v1.6.1/BUILD_AND_RUN.md) — Architecture & platform setup guide
