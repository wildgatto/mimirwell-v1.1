#!/usr/bin/env bash
set -euo pipefail

MAX_RETRIES=3
OLLAMA_HOST="${OLLAMA_HOST:-http://ai.home.fam-lee.net:11434}"
CODER_MODEL="${CODER_MODEL:-ollama_chat/qwen2.5-coder:7b}"
BRANCH="ai-autofix/$(date +%Y%m%d-%H%M%S)"
TEST_DATA_DIR=$(mktemp -d)
trap 'rm -rf "$TEST_DATA_DIR"' EXIT

git checkout -b "$BRANCH"

for ((i=1; i<=MAX_RETRIES; i++)); do
  echo "=== Iteration $i / $MAX_RETRIES ==="
  FAILURE_CONTEXT=""

  # 1. Fast static & unit gate
  if ! (cargo test --workspace && npm --prefix ui run build) > /tmp/build.log 2>&1; then
    FAILURE_CONTEXT=$(tail -n 120 /tmp/build.log)
  else
    # 2. Headless desktop UI run
    cargo build
    eval "$(dbus-launch --sh-syntax)"
    if ! APP_DATA_DIR="$TEST_DATA_DIR" xvfb-run -a --server-args="-screen 0 1440x900x24" \
         npx --prefix e2e wdio run e2e/wdio.conf.js > /tmp/e2e.log 2>&1; then
      FAILURE_CONTEXT=$(tail -n 120 /tmp/e2e.log)
    else
      # 3. Ollama visual inspection across captured screenshots
      VISUAL_FAILED=0
      for img in e2e/artifacts/*.png; do
        if ! python3 scripts/ai_review.py "$img" /tmp/e2e.log > /tmp/vision.json; then
          FAILURE_CONTEXT="Screenshot: $img\n$(cat /tmp/vision.json)"
          VISUAL_FAILED=1
          break
        fi
      done
      if [[ $VISUAL_FAILED -eq 0 ]]; then
        echo "ALL CHECKS PASSED on iteration $i."
        exit 0
      fi
    fi
  fi

  echo "Failure detected. Invoking local Ollama coding agent..."
  OLLAMA_API_BASE="$OLLAMA_HOST" \
    aider --model "$CODER_MODEL" --yes \
    --message "Fix the following build/UI failure without breaking existing tests:\n$FAILURE_CONTEXT"
done

echo "Max retries ($MAX_RETRIES) reached. Inspect branch $BRANCH and /tmp/*.log."
exit 1
