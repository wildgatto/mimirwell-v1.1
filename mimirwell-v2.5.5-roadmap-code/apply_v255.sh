#!/usr/bin/env bash
set -euo pipefail

ALL_PHASES=0
if [[ "${1:-}" == "--all-phases" ]]; then
  ALL_PHASES=1
  shift
fi

TARGET_DIR="${1:-}"
if [[ -z "$TARGET_DIR" || ! -d "$TARGET_DIR" ]]; then
  echo "Usage: bash apply_v255.sh [--all-phases] /path/to/mimirwell-v2.5.5"
  exit 1
fi

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

echo "Applying Phase 1 (mimirwell-v2.5.5) into $TARGET_DIR ..."
cp -v "$SCRIPT_DIR/mimirwell-v2.5.5/Cargo.toml" "$TARGET_DIR/Cargo.toml"
cp -v "$SCRIPT_DIR/mimirwell-v2.5.5/src-tauri/tauri.conf.json" "$TARGET_DIR/src-tauri/tauri.conf.json"
cp -v "$SCRIPT_DIR/mimirwell-v2.5.5/crates/mimirwell-property/src/pro_forma.rs" "$TARGET_DIR/crates/mimirwell-property/src/pro_forma.rs"
cp -v "$SCRIPT_DIR/mimirwell-v2.5.5/crates/mimirwell-property/src/lib.rs" "$TARGET_DIR/crates/mimirwell-property/src/lib.rs"
cp -v "$SCRIPT_DIR/mimirwell-v2.5.5/crates/mimirwell-core/src/models.rs" "$TARGET_DIR/crates/mimirwell-core/src/models.rs"
cp -v "$SCRIPT_DIR/mimirwell-v2.5.5/crates/mimirwell-core/src/db.rs" "$TARGET_DIR/crates/mimirwell-core/src/db.rs"
cp -v "$SCRIPT_DIR/mimirwell-v2.5.5/crates/mimirwell-core/src/property_db.rs" "$TARGET_DIR/crates/mimirwell-core/src/property_db.rs"
cp -v "$SCRIPT_DIR/mimirwell-v2.5.5/src-tauri/src/lib.rs" "$TARGET_DIR/src-tauri/src/lib.rs"
cp -v "$SCRIPT_DIR/mimirwell-v2.5.5/ui/src/api.ts" "$TARGET_DIR/ui/src/api.ts"
cp -v "$SCRIPT_DIR/mimirwell-v2.5.5/ui/src/components/V23BacklogPanels.tsx" "$TARGET_DIR/ui/src/components/V23BacklogPanels.tsx"
cp -v "$SCRIPT_DIR/mimirwell-v2.5.5/ui/src/components/hubs/PropertyHub.tsx" "$TARGET_DIR/ui/src/components/hubs/PropertyHub.tsx"

if [[ "$ALL_PHASES" -eq 1 ]]; then
  echo "Copying Phase 2 (v2.6.0) & Phase 3 (v2.7.0) modules into $TARGET_DIR ..."
  cp -v "$SCRIPT_DIR/phase2-v2.6.0/crates/mimirwell-property/src/phase2_engines.rs" "$TARGET_DIR/crates/mimirwell-property/src/"
  cp -v "$SCRIPT_DIR/phase2-v2.6.0/crates/mimirwell-core/src/property_phase2_db.rs" "$TARGET_DIR/crates/mimirwell-core/src/"
  cp -v "$SCRIPT_DIR/phase2-v2.6.0/src-tauri/src/property_phase2_commands.rs" "$TARGET_DIR/src-tauri/src/"
  cp -v "$SCRIPT_DIR/phase2-v2.6.0/ui/src/components/PropertyPhase2Panel.tsx" "$TARGET_DIR/ui/src/components/"

  cp -v "$SCRIPT_DIR/phase3-v2.7.0/crates/mimirwell-property/src/phase3_engines.rs" "$TARGET_DIR/crates/mimirwell-property/src/"
  cp -v "$SCRIPT_DIR/phase3-v2.7.0/crates/mimirwell-core/src/property_phase3_db.rs" "$TARGET_DIR/crates/mimirwell-core/src/"
  cp -v "$SCRIPT_DIR/phase3-v2.7.0/src-tauri/src/property_phase3_commands.rs" "$TARGET_DIR/src-tauri/src/"
  cp -v "$SCRIPT_DIR/phase3-v2.7.0/ui/src/components/PropertyPhase3Panel.tsx" "$TARGET_DIR/ui/src/components/"
fi

echo "Done! Next run: cd \"$TARGET_DIR\" && cargo test --workspace && npm --prefix ui run build"
