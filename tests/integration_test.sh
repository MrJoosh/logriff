#!/usr/bin/env bash
# Cross-language output verification for LogRiff.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

LINES="${1:-100000}"
if ! [[ "$LINES" =~ ^[0-9]+$ ]] || [[ "$LINES" -lt 1 ]]; then
  echo "usage: $0 [LINES]" >&2
  echo "LINES must be a positive integer" >&2
  exit 1
fi

for cmd in jq python3; do
  if ! command -v "$cmd" >/dev/null 2>&1; then
    echo "missing required command: $cmd" >&2
    exit 1
  fi
done

PYTHON="$ROOT_DIR/python/.venv/bin/python"
if [[ ! -x "$PYTHON" ]]; then
  echo "missing Python venv: $PYTHON" >&2
  echo "run: cd python && uv sync" >&2
  exit 1
fi

TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

now_s() {
  python3 -c 'import time; print(f"{time.time():.6f}")'
}

elapsed_s() {
  python3 - "$1" "$2" <<'PY'
import sys
start = float(sys.argv[1])
end = float(sys.argv[2])
print(f"{end - start:.3f}s")
PY
}

compare() {
  local name="$1"
  echo "comparing python vs $name"
  diff <(jq -S . "$TMP/python.json") <(jq -S . "$TMP/$name.json")
}

run_timed() {
  local name="$1"
  shift
  local start end
  start="$(now_s)"
  "$@" > "$TMP/$name.json"
  end="$(now_s)"
  printf "%-10s %s\n" "$name:" "$(elapsed_s "$start" "$end")" >&2
}

echo "generating $LINES log lines..." >&2
python3 data/generate_logs.py --lines "$LINES" --seed 42 --out "$TMP/test_log.log"

# Python
run_timed python "$PYTHON" -m logriff --format json "$TMP/test_log.log"

# Go
(cd "$ROOT_DIR/go" && go build -o "$TMP/logriff_go" .)
run_timed go "$TMP/logriff_go" --format json "$TMP/test_log.log"

# Rust
cargo build --release --manifest-path "$ROOT_DIR/rust/Cargo.toml" --quiet
run_timed rust "$ROOT_DIR/rust/target/release/logriff" --format json "$TMP/test_log.log"

# C
# Not implemented yet!

# CPP
# Not implemented yet!

# Lua
# Not implemented yet!

# TypeScript
# Not implemented yet!

# Diff outputs
compare go
compare rust
# compare c
# compare cpp
# compare lua
# compare typescript

echo "cross-language outputs match"
