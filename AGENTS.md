# MimirWell Repository — AI Agent Entrypoint

## Active Version
- **Current / Latest:** `mimirwell-v1.2.10/`
- **Archived (Read-Only):** `mimirwell-v1.1.0/`, `mimirwell-v1.1.1/`, `mimirwell-v1.1.2/`, `mimirwell-v1.1.3/`, `mimirwell-v1.1.4/`, `mimirwell-v1.1.5/`, `mimirwell-v1.1.6/`, `mimirwell-v1.1.7/`, `mimirwell-v1.1.8/`, `mimirwell-v1.1.9/`, `mimirwell-v1.2.0/`, `mimirwell-v1.2.1/`, `mimirwell-v1.2.2/`, `mimirwell-v1.2.3/`, `mimirwell-v1.2.4/`, `mimirwell-v1.2.5/` — do not modify archived version folders.

## Required Reading Before Editing
1. Read `mimirwell-v1.2.9/HANDOFF.md` for current state, constraints, and backlog.
2. Read `mimirwell-v1.2.9/AGENTS.md` for hard coding rules and verification commands.

## Versioning Rule
- Never overwrite an existing release version.
- For any new release, copy the latest folder (excluding `target/`, `ui/node_modules/`, and `ui/dist/`) into a new incremented folder (e.g., `mimirwell-v1.2.9/`), update the version in both `Cargo.toml` and `src-tauri/tauri.conf.json`, and update this file's **Active Version** pointer.

## Google Drive Handoff Sync
- Google Drive is mounted locally on the `ai` build server at `/home/greg/GoogleDrive`.
- Copy release handoff docs (`HANDOFF.md`, `AGENTS.md`, `README.md`, and root `AGENTS.md` as `ROOT_AGENTS.md`) directly to `/home/greg/GoogleDrive/mimirwell/v<VERSION>/`.
