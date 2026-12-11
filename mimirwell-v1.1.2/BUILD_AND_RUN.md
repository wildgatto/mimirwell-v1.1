# MimirWell v1.1.0 (Tauri 2 Wealth OS) — Full Feature Build & Handoff Guide

## 1. What's Included in `mimirwell-v1.1.0-tauri2.zip`
* **6-Crate Rust Workspace** (`mimirwell-core`, `mimirwell-market`, `mimirwell-planner`, `mimirwell-ai`, `mimirwell-cli`, `src-tauri`) + **React 19 / TypeScript / Vite** desktop frontend.
* **Connectivity (`mimirwell-core`):** SimpleFIN Bridge (`bridge.simplefin.org` base64 Setup Token claim + 30-day deduplicated sync), GnuCash (Gzipped XML, Plain XML, SQLite3 with `skip_hidden` & `skip_closed`), OFX, QIF, CSV, multi-currency FX conversion (`fx_rates`), linked real-estate/vehicle equity (`linked_asset_id`), and `owner` household filtering (`All`, `Greg`, `Tammy`, `Joint`).
* **Net Worth & Balance Sheet:** Liquid vs. Illiquid Net Worth, Net Equity badges on leveraged assets, historical snapshots, Debt-to-Asset %, Savings Rate %, and Emergency Runway (months).
* **Cash & Flow:** Unified register with expandable split drawer, safe two-step `delete_account`, `↑ Parent` rollup jump, Flexible Budgets with rollover, Smart Rules, Recurring Bills, and 90-Day Cash Flow Forecast.
* **Portfolio & Alpha:** Consolidated holdings, Weighted Expense Ratio & Fee Drag, Estimated Annual Dividends & Yield, Target Allocation Drift & Rebalancing Plan, Watchlist & Buy-Target Price Alerts, Quantitative Stock Screener, Local Ollama AI Research Dossier, and Pre-Trade Impact Simulator (30-day IRA wash-sale guard + 2026 `$218,000` MFJ IRMAA cliff check).
* **Goals & Debt Lab:** Priority Savings Goals with required monthly contributions + Snowball vs. Avalanche Debt Payoff Comparison.
* **Retirement & 2026/2027 Tax Lab:** Dual-spouse Monte Carlo simulation, Life-Event What-If modeling, 2026 & 2027 IRS contribution limits (401k `$24,500`/`$25,500`, IRA `$7,500`/`$8,600` 50+, Family HSA `$8,750`/`$9,000`), and 2026 IRMAA cliff headroom.
* **AI & Automation:** Built-in Local Ollama Wealth Assistant chat, Action Inbox alerts, `mimirwell-cli --digest` weekly report, and 1-click **ICE Estate Binder** Markdown export.

## 2. Build & Run on Ubuntu (`ai`) / Fedora / CachyOS
```bash
mkdir -p /mnt/ssd/source/mimirwell-v1.1
cd /mnt/ssd/source/mimirwell-v1.1
unzip -o ~/Downloads/mimirwell-v1.1.0-tauri2.zip
cd mimirwell-v1.1.0
cargo test --workspace
npm --prefix ui install
./build_v1.sh
```
