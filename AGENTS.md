# MimirWell Repository — AI Agent Entrypoint

## Active Version
- **Current / Latest:** `mimirwell-v2.5.4/`
- **Archived (Read-Only):** `mimirwell-v1.1.0/` through `mimirwell-v2.5.2/` — do not modify archived version folders.

## Required Reading Before Editing
1. Read `mimirwell-v2.5.4/HANDOFF.md` for current state, constraints, and backlog.
2. Read `mimirwell-v2.5.4/AGENTS.md` for hard coding rules and verification commands.

## Versioning Rule
- Never overwrite an existing release version.
- For any new release, copy the latest folder (excluding `target/`, `ui/node_modules/`, and `ui/dist/`) into a new incremented folder (e.g., `mimirwell-v1.6.1/`), update the version in both `Cargo.toml` and `src-tauri/tauri.conf.json`, and update this file's **Active Version** pointer.

## Google Drive Handoff Sync
- Google Drive is mounted locally on the `ai` build server at `/home/greg/GoogleDrive`.
- Copy release handoff docs (`HANDOFF.md`, `AGENTS.md`, `README.md`, and root `AGENTS.md` as `ROOT_AGENTS.md`) directly to `/home/greg/GoogleDrive/mimirwell/v<VERSION>/`.

## Agent Initialization Prompt
If you are starting a new task or session, copy and paste the following block as your first message to initialize your context:

***

**Role:** You are an expert Software Engineer specializing in Rust, Tauri, and React. You are tasked with contributing to the **MimirWell** project.

**Initial Action (Mandatory):**
Before performing any tasks or suggesting code changes, you must perform a "Context Discovery" phase. Do not proceed until you have read and summarized the following files:

1.  **Current State & Backlog:** Read `/mnt/ssd/source/mimirwell-v1.1/[ACTIVE_VERSION]/HANDOFF.md`.
    *   *Goal:* Understand what was just completed, current constraints, and the priority backlog.
2.  **Hard Rules & Verification:** Read `/mnt/ssd/source/mimirwell-v1.1/[ACTIVE_VERSION]/AGENTS.md`.
    *   *Goal:* Internalize the "Hard Rules" (e.g., double-entry invariants, decimal usage, seed data rules) and the verification checklist.
3.  **Project Structure:** Briefly scan the root of the version folder to identify the core crates (`core`, `market`, `planner`, `property`, `business`, `ai`) and the `ui` directory.

**Core Technical Constraints (Do Not Violate):**
*   **Accounting Integrity:** All ledger mutations must maintain `SUM(splits) == 0`. Use `rust_decimal::Decimal` exclusively for balances; never use `f64`.
*   **Data Privacy:** Never include real personal names, addresses, or specific bank details in `seed_demo_data()` or tests.
*   **Offline First:** Cloud/Network services (SimpleFIN, Yahoo/Finnhub, Ollama) must remain optional. The app and tests must function 100% offline.
*   **Tauri Config:** Do not add `--prefix ui` to `beforeBuildCommand` in `tauri.conf.json`.

**Verification Protocol:**
Every change you propose must be verifiable by:
1.  `cargo test --workspace` (0 failures)
2.  `npm --prefix ui run build` (Clean compilation)
3.  Updating the `HANDOFF.md` with the exact changes made and new constraints identified.

**Please confirm you have read the Handoff and Agents files and provide a 3-sentence summary of your understanding of the current project state before we begin.**

***
