# MimirWell v1.1 (Tauri 2 Wealth OS)

MimirWell is a local-first personal wealth, portfolio, and retirement planning desktop application built with a **6-crate Rust workspace** (`mimirwell-core`, `mimirwell-market`, `mimirwell-planner`, `mimirwell-ai`, `mimirwell-cli`, `src-tauri`) and a **React 19 / TypeScript / Vite** frontend.

## Repository Structure

- `mimirwell-v1.1.0/` — Main workspace root
  - `crates/` — Core Rust libraries and CLI (`mimirwell-core`, `mimirwell-market`, `mimirwell-planner`, `mimirwell-ai`, `mimirwell-cli`)
  - `src-tauri/` — Tauri 2 desktop backend
  - `ui/` — React 19 + TypeScript + Vite frontend
  - `systemd/` — Systemd service units
  - `build_v1.sh` — Build script
  - `BUILD_AND_RUN.md` — Detailed feature overview and build instructions

## Quick Start

```bash
cd mimirwell-v1.1.0
cargo test --workspace
npm --prefix ui install
./build_v1.sh
```

See [mimirwell-v1.1.0/BUILD_AND_RUN.md](mimirwell-v1.1.0/BUILD_AND_RUN.md) for full details.
