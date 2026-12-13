# MimirWell v1.6.0 (Tauri 2 Wealth OS) — Build & Verification Guide

## 1. Architecture
* **6-Crate Rust Workspace** (`mimirwell-core`, `mimirwell-market`, `mimirwell-planner`, `mimirwell-ai`, `mimirwell-cli`, `src-tauri`) + **React 19 / TypeScript / Vite** desktop frontend.
* **Connectivity & Bookkeeping (`mimirwell-core`):** SimpleFIN Bridge (`bridge.simplefin.org` Basic Auth claim + deduplicated sync), GnuCash (Gzipped XML, Plain XML, SQLite3 with `skip_hidden` & `skip_closed` and 6dp quantities), OFX/QFX, QIF, CSV (`csv::ReaderBuilder`), multi-currency FX conversion with historical rates (`fx_rate_history`), linked real-estate/vehicle equity (`linked_asset_id`), and `owner` household filtering (`All`, `Primary`, `Spouse`, `Joint`).
* **Theme Studio & 6-Hub Studio (`ui/src/`):** 5 curated themes (`obsidian`, `midnight-emerald`, `nordic-slate`, `ivory-editorial`, `warm-parchment`), Cozy/Compact density toggle, collapsible sidebar rail, Privacy Mode mask, and modular `CommandCenterHub`, `CashFlowHub`, `PortfolioHub`, `GoalsDebtHub`, `RetirementTaxHub`, and `VaultHub`.
* **Portfolio, Tax & Retirement (`mimirwell-market`, `mimirwell-planner`):** FIFO/LIFO/HIFO/MinTax/AvgCost lot disposal, IRS Form 8949 CSV/HTML export, `$3,000` multi-year capital loss carryforward, `3.8%` NIIT estimation, Tax-Loss Harvesting (TLH) radar, SPY benchmark risk/concentration analytics, 50-state+DC retirement tax brackets, Multi-Year Roth Conversion Ladder, FIRE/Coast FIRE, Guyton-Klinger guardrails, SoRR stress tests, and estate legacy modeling.

## 2. Build & Verification on Linux (`ai` / Fedora / CachyOS)
```bash
cd mimirwell-v1.6.0
cargo test --workspace
npm --prefix ui install
./build_v1.sh
```
