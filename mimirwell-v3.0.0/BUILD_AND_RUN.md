# MimirWell v2.6.4 (Tauri 2 Wealth OS) — Build & Verification Guide

## 1. Architecture
* **8-Crate Rust Workspace** (`mimirwell-core`, `mimirwell-market`, `mimirwell-planner`, `mimirwell-property`, `mimirwell-business`, `mimirwell-ai`, `mimirwell-cli`, `src-tauri`) + **React 19 / TypeScript / Vite** desktop frontend.
* **Cross-Platform Storage (`mimirwell_core::default_data_dir`):** Uses `%LOCALAPPDATA%\mimirwell\` on Windows, `~/Library/Application Support/mimirwell/` on macOS, and `$XDG_DATA_HOME/mimirwell/` or `~/.local/share/mimirwell/` on Linux.
* **Connectivity & Bookkeeping (`mimirwell-core`):** SimpleFIN Bridge (`bridge.simplefin.org` Basic Auth claim + deduplicated sync), GnuCash (Gzipped XML, Plain XML, SQLite3 with `skip_hidden` & `skip_closed` and 6dp quantities), OFX/QFX, QIF, CSV (`csv::ReaderBuilder`), multi-currency FX conversion with historical rates (`fx_rate_history`), linked real-estate/vehicle equity (`linked_asset_id`), and `owner` household filtering (`All`, `Primary`, `Spouse`, `Joint`).
* **Theme Studio & 6-Hub Studio (`ui/src/`):** 5 curated themes (`obsidian`, `midnight-emerald`, `nordic-slate`, `ivory-editorial`, `warm-parchment`), Cozy/Compact density toggle, collapsible sidebar rail, Privacy Mode mask, and modular `CommandCenterHub`, `CashFlowHub`, `PortfolioHub`, `GoalsDebtHub`, `RetirementTaxHub`, and `VaultHub`.
* **Portfolio, Tax & Retirement (`mimirwell-market`, `mimirwell-planner`):** FIFO/LIFO/HIFO/MinTax/AvgCost lot disposal, IRS Form 8949 CSV/HTML export, `$3,000` multi-year capital loss carryforward, `3.8%` NIIT estimation, Tax-Loss Harvesting (TLH) radar, SPY benchmark risk/concentration analytics, 50-state+DC retirement tax brackets, Multi-Year Roth Conversion Ladder, FIRE/Coast FIRE, Guyton-Klinger guardrails, SoRR stress tests, and estate legacy modeling.

## 2. Build & Verification on Linux (Linux / Fedora / CachyOS)
```bash
cd mimirwell-v2.6.4
cargo test --workspace
npm --prefix ui install
./build_v1.sh
```

## 3. Build on Windows 10/11 (NSIS `.exe` & `.msi`)
```powershell
cd mimirwell-v2.6.4
.\build_windows.ps1
```
Or cross-compile Windows NSIS installer from Linux (`cargo-xwin` + `nsis` + `llvm`/`lld`):
```bash
./build_windows_cross.sh
```
