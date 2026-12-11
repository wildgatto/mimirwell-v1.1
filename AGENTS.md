# MimirWell Repository — AI Agent Entrypoint

## Active Version
- **Current / Latest:** `mimirwell-v1.1.1/`
- **Archived (Read-Only):** `mimirwell-v1.1.0/` — do not modify archived version folders.

## Required Reading Before Editing
1. Read `mimirwell-v1.1.1/HANDOFF.md` for current state, constraints, and backlog.
2. Read `mimirwell-v1.1.1/AGENTS.md` for hard coding rules and verification commands.

## Versioning Rule
- Never overwrite an existing release version.
- For any new release, copy the latest folder (excluding `target/`, `ui/node_modules/`, and `ui/dist/`) into a new incremented folder (e.g., `mimirwell-v1.1.2/`), update the version in both `Cargo.toml` and `src-tauri/tauri.conf.json`, and update this file's **Active Version** pointer.
