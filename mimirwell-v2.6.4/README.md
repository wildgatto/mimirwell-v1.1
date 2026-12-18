# MimirWell Wealth OS (`v2.6.4`)

MimirWell is a local-first, privacy-focused personal finance and wealth management desktop application built with a **7-crate Rust Cargo Workspace**, **Tauri 2**, **React 19 / TypeScript / Vite**, and bundled **SQLite3** (`rusqlite`).

## Personal Project and Financial Disclaimer

MimirWell is a personal, independently developed project. It is provided for general informational and educational purposes only and **must not be used as a substitute for professional financial advice**.

Nothing in MimirWell constitutes investment, tax, legal, retirement, insurance, or accounting advice. Results, estimates, projections, quotes, and automated recommendations may be incomplete or incorrect. Consult a qualified professional before making financial decisions.

**Use MimirWell at your own risk.** The project is provided "as is," without warranty of any kind. You are solely responsible for your data, account entries, backups, tax reporting, and all actions taken based on the software.

## License

MimirWell is free software licensed under the **GNU General Public License v3.0 or later**. See the repository [LICENSE](../../LICENSE).

---

## Architecture & Workspace Layout

```text
mimirwell-v2.6.4/
├── Cargo.toml                  # Workspace manifest (v2.6.4)
├── build_v1.sh                 # Full Linux test, UI build, CLI & bundle script
├── build_windows.ps1           # Windows PowerShell test, UI build & NSIS/MSI installer script
├── build_windows_cross.sh      # Linux -> Windows x86_64-pc-windows-msvc cross-compile helper
├── crates/
│   ├── mimirwell-core/         # SQLite3 ledger, double-entry engine, GnuCash/QFX/OFX/QIF/CSV/SimpleFIN I/O, backups, sync
│   ├── mimirwell-market/       # Yahoo/Finnhub quotes, quantitative stock screener, pre-trade simulator, tax lots
│   ├── mimirwell-planner/      # Dual-spouse Monte Carlo, 2026/2027 IRS limits, IRMAA cliff, Roth ladder & life-events
│   ├── mimirwell-property/     # Real estate/vehicle/equipment tracking, FRED HPI comps, Schedule E rental tracking
│   ├── mimirwell-business/     # CRM, quotes, invoices, partial payments, AR aging, recurring billing, Schedule C P&L
│   ├── mimirwell-ai/           # Local Ollama REST client (default: http://localhost:11434) + offline fallback
│   └── mimirwell-cli/          # Headless CLI for systemd timers (--update-quotes, --run-screener, --digest)
├── src-tauri/                  # Tauri 2 Rust backend, commands, icons, tauri.conf.json
├── ui/                         # React 19 + TypeScript + Vite frontend (8 Wealth OS hubs)
└── systemd/                    # Optional systemd --user service & timer units
```

## Core Features

1. **Command Center:** Liquid vs. illiquid net worth, savings rate, emergency runway, debt-to-asset ratio, collapsible linked balance sheet rollups with leveraged equity badges, Action Inbox alerts, and a built-in Local Ollama Wealth Assistant.
2. **Cash & Flow:** Double-entry register (`SUM(splits) == 0` with `rust_decimal`), expandable split drawer, hierarchical account rollup tree, safe two-step account deletion, rollover budgets, and 90-day cash flow forecasting.
3. **Portfolio & Alpha:** Holdings & tax buckets, weighted expense ratio & fee drag, dividend/yield estimates, quantitative stock screener, local Ollama AI research dossiers, and pre-trade impact simulation (wash-sale & IRMAA checks).
4. **Goals & Debt Lab:** Savings milestone tracking and Snowball vs. Avalanche debt payoff modeling.
5. **Retirement & Tax Lab:** Dual-spouse Monte Carlo simulation with interactive **P10 / P50 / P90 Percentile Fan SVG chart**, life-event modeling, 2026/2027 IRS contribution limits, and 2026/2027 MFJ IRMAA cliff headroom.
6. **Vault & Data Hub:** Optional SimpleFIN Bridge sync, direct `.gnucash` importer (XML/Gzip/SQLite3 with `Skip hidden` & `Skip closed`), **3-Step Guided Statement & Book Import Wizard** (`.qfx` / `.ofx` / `.qif` with one-click **Create Starter Accounts** helper), **Book Management** (**Start Empty Book** with WAL checkpoint + `VACUUM`, plus opt-in **Load Demo Book**), atomic `VACUUM INTO` backups, and Estate/ICE Binder export.

---

## Prerequisites

* **Rust:** `1.94+` (or generate lockfile with `--config resolver.incompatible-rust-versions='"fallback"'` on `1.93.x`)
* **Node.js & npm:** Node 20+
* **Tauri CLI v2:** `cargo install tauri-cli --version "^2" --locked`
* **Linux System Libraries:**
  * **Ubuntu/Debian:** `sudo apt install -y libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev rpm`
  * **Fedora:** `sudo dnf install -y webkit2gtk4.1-devel openssl-devel curl wget file libappindicator-gtk3-devel librsvg2-devel gtk3-devel`
  * **Arch/CachyOS:** `sudo pacman -S --needed webkit2gtk-4.1 base-devel curl wget file openssl appmenu-gtk-module libappindicator-gtk3 librsvg`
* **Windows Prerequisites (Native or Cross-Compile):**
  * **Native Windows 10/11:** Visual Studio Build Tools 2022 (`Desktop development with C++` + Windows SDK), Rust `x86_64-pc-windows-msvc`, Node.js 20+, WebView2 Runtime (built into Windows 11).
  * **Linux Cross-Compile (`build_windows_cross.sh`):** `rustup target add x86_64-pc-windows-msvc`, `cargo install cargo-xwin`, `nsis`, `lld`, `llvm`, `clang`.

---

## Build, Test & Run

```bash
cd mimirwell-v2.6.4

# 1. Run workspace unit & integration tests
cargo test --workspace

# 2. Install UI dependencies & run in dev mode
npm --prefix ui install
cargo tauri dev

# 3. Build production CLI & Linux desktop bundles (.deb, .rpm, .AppImage)
./build_v1.sh
# Or build Tauri bundles directly:
APPIMAGE_EXTRACT_AND_RUN=1 cargo tauri build

# 4. Build Windows installers on Windows PowerShell (.exe NSIS & .msi):
.\build_windows.ps1
```

### Headless CLI Smoke Test

```bash
./target/release/mimirwell-cli --run-screener --digest
```

### Linux Wayland / NVIDIA Note

If WebKitGTK renders a blank window on Wayland/NVIDIA systems, launch with:

```bash
WEBKIT_DISABLE_DMABUF_RENDERER=1 mimirwell
```
