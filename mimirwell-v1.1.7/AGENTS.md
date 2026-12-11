# AI Agent Instructions (`AGENTS.md`)

Read `HANDOFF.md` and `README.md` in this version folder before editing any files.

## Hard Rules

1. **Always Increment Version & Folder:** Never overwrite an existing release version number. For every new release, create a new versioned folder (e.g., `mimirwell-v1.1.7/`) and bump the version in both `Cargo.toml` and `src-tauri/tauri.conf.json`.
2. **Keep Seed Data Generic & Opt-In:** Never introduce real personal names, street addresses, city names, specific personal banks, or vehicle models into `seed_demo_data()`, tests, or UI defaults. Never auto-seed on startup.
3. **Preserve Double-Entry Invariants:** All ledger mutations must maintain `SUM(splits) == 0` using `rust_decimal::Decimal` (never `f64` for accounting balances).
4. **Keep Cloud/Network Services Optional:** SimpleFIN Bridge, Yahoo/Finnhub quotes, and Ollama must remain strictly optional; the app and tests must work 100% offline.
5. **Tauri Build Config:** Keep `beforeBuildCommand` as `npm run build` in `src-tauri/tauri.conf.json` (do not add `--prefix ui`, as `cargo-tauri` already runs inside `ui/`).
6. **Never Commit Build Artifacts:** Ensure `target/`, `ui/node_modules/`, `ui/dist/`, and `*.db*` remain gitignored.

## Verification Checklist Before Finishing Any Change

1. `cargo test --workspace` passes with 0 failures.
2. `npm --prefix ui run build` compiles TypeScript and Vite cleanly.
3. `APPIMAGE_EXTRACT_AND_RUN=1 cargo tauri build` succeeds (if desktop/packaging files were touched).
4. `./target/release/mimirwell-cli --run-screener --digest` runs cleanly (if CLI/core/market crates were touched).
5. Update `HANDOFF.md` with exact changes, new constraints, and updated next steps.

## Google Drive Mount (`ai`)
- Google Drive is mounted locally at `/home/greg/GoogleDrive`. Sync release docs directly via `cp` to `/home/greg/GoogleDrive/mimirwell/v<VERSION>/` (no `rclone copy` needed).
