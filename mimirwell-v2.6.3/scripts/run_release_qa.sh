#!/usr/bin/env bash
set -a && source .env.local && set +a


set -euo pipefail

# One-command remote QA runner: syncs the current (or specified) release folder
# to qa-vm, runs unit/build/headless E2E tests, and runs Ollama visual QA.
#
# Usage:
#   cd mimirwell-v2.6.0 && ./scripts/run_release_qa.sh
#   ./mimirwell-v2.6.0/scripts/run_release_qa.sh mimirwell-v2.6.0

QA_HOST="${QA_HOST:-}"
OLLAMA_HOST="${OLLAMA_HOST:-http://localhost:11434}"
if [[ -z "$QA_HOST" ]]; then
  echo "Error: set QA_HOST (e.g. export QA_HOST=user@qa-host)" >&2
  exit 1
fi

if [[ $# -ge 1 ]]; then
  RELEASE_DIR="$(cd "$1" && pwd)"
else
  RELEASE_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
fi
RELEASE_NAME="$(basename "$RELEASE_DIR")"

echo "=== [1/4] Syncing $RELEASE_NAME to $QA_HOST:~/$RELEASE_NAME ==="
rsync -az --delete \
  --exclude 'target/' \
  --exclude 'ui/node_modules/' \
  --exclude 'ui/dist/' \
  --exclude 'e2e/node_modules/' \
  "$RELEASE_DIR/" "$QA_HOST:~/$RELEASE_NAME/"

echo "=== [2/4] Building & running unit tests on $QA_HOST ==="
ssh -o BatchMode=yes "$QA_HOST" bash -s -- "$RELEASE_NAME" <<'EOF'
set -euo pipefail
source "$HOME/.cargo/env"
cd "$HOME/$1"
npm --prefix ui install --no-audit --no-fund
npm --prefix e2e install --no-audit --no-fund
cargo test --workspace
cargo clippy --workspace --all-targets || echo "WARN: clippy reported issues"
npm --prefix ui test
npm --prefix ui run build
cargo build
EOF

echo "=== [3/4] Running headless E2E smoke test on $QA_HOST ==="
ssh -o BatchMode=yes "$QA_HOST" bash -s -- "$RELEASE_NAME" <<'EOF'
set -euo pipefail
cd "$HOME/$1"

pkill -x tauri-driver || true
pkill -x WebKitWebDriver || true

TEST_DATA_DIR=$(mktemp -d)
npm --prefix ui run dev -- --port 1420 > /tmp/vite.log 2>&1 &
VITE_PID=$!
trap 'kill "$VITE_PID" 2>/dev/null || true; rm -rf "$TEST_DATA_DIR"' EXIT

sleep 2
eval "$(dbus-launch --sh-syntax)"
APP_DATA_DIR="$TEST_DATA_DIR" xvfb-run -a --server-args="-screen 0 1440x900x24" \
  npx --prefix e2e wdio run e2e/wdio.conf.js 2>&1 | tee /tmp/e2e.log
EOF

echo "=== [4/4] Running Ollama visual QA ($OLLAMA_HOST) ==="
ssh -o BatchMode=yes "$QA_HOST" bash -s -- "$RELEASE_NAME" "$OLLAMA_HOST" <<'EOF'
set -euo pipefail
cd "$HOME/$1"
export OLLAMA_HOST="$2"

FOUND=0
FAILURES=0
for img in e2e/artifacts/*.png artifacts/*.png; do
  if [[ -f "$img" ]]; then
    FOUND=1
    echo "--- Reviewing $img ---"
    if ! python3 scripts/ai_review.py "$img" /tmp/e2e.log; then
      FAILURES=$((FAILURES+1))
    fi
  fi
done

if [[ $FOUND -eq 0 ]]; then
  echo "ERROR: No screenshots found in e2e/artifacts/ or artifacts/." >&2
  exit 1
fi
if [[ $FAILURES -gt 0 ]]; then
  echo "ERROR: $FAILURES screenshot(s) failed visual review." >&2
  exit 1
fi
EOF

echo "=== ALL QA CHECKS PASSED for $RELEASE_NAME ==="
