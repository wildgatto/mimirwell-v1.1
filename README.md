# MimirWell

**MimirWell** is an offline-first, local SQLite personal finance, double-entry accounting, portfolio analytics, property & asset management, small-business/CRM, tax-lot optimization, retirement planning, and local-AI wealth workspace built with **Rust**, **Tauri 2**, **React 19**, **TypeScript**, and **SQLite3** (`rusqlite`).

## Personal Project and Financial Disclaimer

MimirWell is a personal, independently developed project. It is provided for general informational and educational purposes only and **must not be used as a substitute for professional financial advice**.

Nothing in MimirWell constitutes investment, tax, legal, retirement, insurance, or accounting advice. Results, estimates, projections, quotes, and automated recommendations may be incomplete or incorrect. Consult a qualified professional before making financial decisions.

**Use MimirWell at your own risk.** The project is provided "as is," without warranty of any kind. You are solely responsible for your data, account entries, backups, tax reporting, and all actions taken based on the software.

## License

MimirWell is free software licensed under the **GNU General Public License v3.0 or later**. See [LICENSE](LICENSE).

## Active Release

* **Current / Latest:** [`mimirwell-v2.6.4/`](mimirwell-v2.6.4/README.md) — 8-crate Rust workspace, 8-hub React/TypeScript UI, SQLite schema `v30` (`PRAGMA user_version = 30`), `rust_decimal` double-entry ledger enforcement (`SUM(splits) == 0`), typed `thiserror` Tauri error taxonomy, production wash-sale simulation, and Vitest frontend test suite.
* **Archived Versions (Read-Only):** `mimirwell-v2.6.3/`.

## Architecture & Workspace

* **Backend Crates (`mimirwell-v2.6.4/crates/`):**
  * `mimirwell-core` — SQLite3 double-entry ledger, GnuCash/QFX/OFX/QIF/CSV/SimpleFIN I/O, reports, and encrypted `MWBAK2` backups
  * `mimirwell-market` — Quotes, quantitative stock screener, tax lots, wash-sale engine, options wheel, and rebalance basket
  * `mimirwell-planner` — Dual-spouse Monte Carlo, 2026/2027 IRS limits, IRMAA/ACA cliffs, Roth ladder, and debt payoff
  * `mimirwell-property` — Real estate, vehicles, equipment & collectibles, maintenance, warranties, leases, and Schedule E / MACRS
  * `mimirwell-business` — CRM, quotes, invoices, AP/1099-NEC, time & mileage tracking, catalog, and Schedule C / Solo 401(k)
  * `mimirwell-ai` — Optional local Ollama or API-based wealth assistant with offline fallback
  * `mimirwell-cli` — Headless CLI for automated quotes, screener, digests, exports, and backups
* **Desktop App:** `src-tauri/` (Tauri 2 Rust backend) + `ui/` (React 19, TypeScript, Vite) across **8 hubs**: *Command Center*, *Cash & Flow*, *Portfolio*, *Goals & Debt*, *Retirement & Tax*, *Property & Assets*, *Business & CRM*, and *Vault & Estate*.

## Local Data Paths

* **Windows:** `%LOCALAPPDATA%\mimirwell\mimirwell.db` (`%APPDATA%` / `%USERPROFILE%\AppData\Local\mimirwell` fallbacks; receipts under `%LOCALAPPDATA%\mimirwell\receipts\`).
* **Linux:** `$XDG_DATA_HOME/mimirwell/mimirwell.db` or `~/.local/share/mimirwell/mimirwell.db`.
* **macOS:** `~/Library/Application Support/mimirwell/mimirwell.db`.

> **Security Note:** All core features run 100% offline; SimpleFIN, market quote feeds, and Ollama/LLM providers are strictly opt-in. The active SQLite ledger (`mimirwell.db`) is stored locally with restricted user file permissions rather than full-database SQLCipher encryption—use OS full-disk encryption (BitLocker, LUKS, FileVault) alongside MimirWell's passphrase-encrypted `MWBAK2` backups.

## Build & Verification

### Linux (`.deb`, `.rpm`, `.AppImage` + CLI)
```bash
cd mimirwell-v2.6.4
cargo test --workspace
npm --prefix ui install
npm --prefix ui test
npm --prefix ui run build
cargo build --release -p mimirwell-cli
APPIMAGE_EXTRACT_AND_RUN=1 cargo tauri build   # or ./build_v1.sh
```

> **Wayland / NVIDIA Note:** If WebKitGTK renders a blank window, launch with `WEBKIT_DISABLE_DMABUF_RENDERER=1 mimirwell`.

### Windows 10/11 (`.exe` NSIS & `.msi` + CLI)
Prerequisites: Visual Studio Build Tools 2022 (`Desktop development with C++` + Windows 10/11 SDK), Rust (`x86_64-pc-windows-msvc`), Node.js 20+, and Microsoft Edge WebView2 Runtime (preinstalled on Windows 11).
```powershell
cd mimirwell-v2.6.4
.\build_windows.ps1
```
Outputs are written to `target\release\mimirwell.exe`, `target\release\mimirwell-cli.exe`, `target\release\bundle\nsis\`, and `target\release\bundle\msi\`.

### Cross-Compile Windows from Linux & CI
* **Linux -> Windows (`build_windows_cross.sh`):** Install `rustup target add x86_64-pc-windows-msvc`, `cargo install --locked cargo-xwin`, and `nsis lld llvm clang`, then run `./build_windows_cross.sh`.
* **GitHub Actions:** Move or mirror [`mimirwell-v2.6.4/.github/workflows/build.yml`](mimirwell-v2.6.4/.github/workflows/build.yml) to `.github/workflows/build.yml` at the repository root (and update its `working-directory` to `mimirwell-v2.6.4`) to enable automated `ubuntu-24.04` and `windows-latest` CI builds.

## Documentation & Handoff

* [mimirwell-v2.6.4/HANDOFF.md](mimirwell-v2.6.4/HANDOFF.md) — Current `v2.6.3` release state, verification status, and backlog
* [mimirwell-v2.6.4/AGENTS.md](mimirwell-v2.6.4/AGENTS.md) — Development rules and verification checklist
* [mimirwell-v2.6.4/README.md](mimirwell-v2.6.4/README.md) — Workspace details and platform prerequisites
* [mimirwell-v2.6.4/BUILD_AND_RUN.md](mimirwell-v2.6.4/BUILD_AND_RUN.md) — Architecture & platform setup guide
