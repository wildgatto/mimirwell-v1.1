#!/usr/bin/env bash
set -euo pipefail

# MimirWell v2.6.4 -> v3.0.0 release scaffold & version-bump script
# Run from the repository root (e.g., /mnt/ssd/source/mimirwell-v1.1)

FROM_VER="${1:-2.6.4}"
TO_VER="${2:-3.0.0}"
FROM_DIR="mimirwell-v${FROM_VER}"
TO_DIR="mimirwell-v${TO_VER}"
PATCH_FILE="${3:-patches/01-v3-roadmap-and-hosted-db-docs.patch}"

if [[ ! -d "${FROM_DIR}" ]]; then
  echo "ERROR: Source directory '${FROM_DIR}' not found. Run this from the repo root." >&2
  exit 1
fi

if [[ -e "${TO_DIR}" ]]; then
  echo "ERROR: Target directory '${TO_DIR}' already exists. Remove or rename it first." >&2
  exit 1
fi

echo "==> 1. Duplicating ${FROM_DIR}/ -> ${TO_DIR}/ (excluding build artifacts)..."
rsync -a \
  --exclude 'target/' \
  --exclude 'ui/node_modules/' \
  --exclude 'ui/dist/' \
  "${FROM_DIR}/" "${TO_DIR}/"

echo "==> 2. Bumping version strings (${FROM_VER} -> ${TO_VER})..."
python3 - "${FROM_VER}" "${TO_VER}" "${TO_DIR}" << 'PYEOF'
import pathlib, re, sys

from_ver, to_ver, to_dir = sys.argv[1], sys.argv[2], pathlib.Path(sys.argv[3])
from_dir_name = f"mimirwell-v{from_ver}"
to_dir_name = f"mimirwell-v{to_ver}"

def replace_in_file(path: pathlib.Path, replacements: list[tuple[str, str]]) -> bool:
    if not path.is_file():
        return False
    original = path.read_text(encoding="utf-8")
    updated = original
    for old, new in replacements:
        updated = updated.replace(old, new)
    if updated != original:
        path.write_text(updated, encoding="utf-8")
        print(f"  updated {path}")
        return True
    return False

# 1. Cargo.toml files inside the new version directory
for cargo_toml in [to_dir / "Cargo.toml", to_dir / "src-tauri" / "Cargo.toml", *sorted((to_dir / "crates").glob("*/Cargo.toml"))]:
    replace_in_file(cargo_toml, [
        (f'version = "{from_ver}"', f'version = "{to_ver}"'),
    ])

# 2. Tauri config
replace_in_file(to_dir / "src-tauri" / "tauri.conf.json", [
    (f'"version": "{from_ver}"', f'"version": "{to_ver}"'),
])

# 3. Root repo pointers (README.md, AGENTS.md, CI workflow)
for root_file in [
    pathlib.Path("README.md"),
    pathlib.Path("AGENTS.md"),
    pathlib.Path(".github/workflows/build.yml"),
]:
    replace_in_file(root_file, [
        (from_dir_name, to_dir_name),
        (f"v{from_ver}", f"v{to_ver}"),
        (from_ver, to_ver),
    ])
PYEOF

if [[ -f "${PATCH_FILE}" ]]; then
  echo "==> 3. Applying v3 roadmap & hosted DB docs patch (${PATCH_FILE})..."
  git apply "${PATCH_FILE}"
else
  echo "==> 3. Skipping patch: '${PATCH_FILE}' not found (save it there and run: git apply ${PATCH_FILE})"
fi

echo
echo "==> Done! Review changes before committing:"
echo "    git status"
echo "    git diff README.md AGENTS.md .github/workflows/build.yml"
echo "    cd ${TO_DIR} && cargo test --workspace"