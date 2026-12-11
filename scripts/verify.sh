#!/usr/bin/env bash
# The single gate: everything that can be checked without hardware.
#   ./scripts/verify.sh            # all
#   FAST=1 ./scripts/verify.sh     # skip the CAD rebuild and the xtensa build
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
step() { printf '\n==> %s\n' "$*"; }

step "sim: generated files are current (codegen, fixtures)"
(cd "$ROOT/sim" && uv run drone check)

step "sim: controller design meets its margins"
(cd "$ROOT/sim" && uv run drone design | tail -14)

step "sim: ruff + pytest (model, design, contracts, firmware in the loop)"
(cd "$ROOT/firmware" && cargo build --release -q -p drone-sitl)
(cd "$ROOT/sim" && uv run ruff check . && uv run pytest -q)

step "firmware host crates: fmt + clippy + test"
(cd "$ROOT/firmware" && cargo fmt --all --check && cargo clippy -q --all-targets -- -D warnings && cargo test -q 2>&1 | grep -E "^test result|FAILED|panicked|error" )

if [ -z "${FAST:-}" ] && [ -f "$HOME/export-esp.sh" ]; then
  step "firmware: xtensa-esp32s3 build + clippy + fmt (not flashed)"
  # shellcheck disable=SC1090
  (cd "$ROOT/firmware/drone-fw" && . "$HOME/export-esp.sh" && cargo fmt --check && (cd ../drone-board && cargo fmt --check) \
    && cargo build --release -q 2>&1 | { grep -E "^error" -A12 || true; } && cargo clippy --release -q -- -D warnings 2>/dev/null)
  ls -l "$ROOT/firmware/target-xtensa/xtensa-esp32s3-none-elf/release/drone-fw" | awk '{print "drone-fw ELF:", $5, "bytes"}'
else
  echo "(xtensa build skipped)"
fi

if [ -z "${FAST:-}" ]; then
  step "CAD: rebuild from params.toml with its self-checks"
  (cd "$ROOT/hardware/cad" && ./cad.sh | tail -12)
  git -C "$ROOT" diff --quiet -- hardware/cad/CAD_REPORT.md || echo "note: CAD_REPORT.md changed: commit it"
  step "wiring pictures"
  (cd "$ROOT/sim" && uv run python ../hardware/schematics/gen_wiring.py)
else
  echo "(CAD rebuild skipped)"
fi

step "no placeholders left in the docs"
if grep -rn "TODO" "$ROOT/README.md" "$ROOT/hardware/bom.md" "$ROOT/docs" --include="*.md" \
     --exclude-dir=node_modules --exclude-dir=latex; then
  echo "placeholders found"; exit 1
fi

if [ -d "$ROOT/video/node_modules" ]; then
  step "video: pnpm verify"
  (cd "$ROOT/video" && pnpm verify)
else
  echo "(video skipped: cd video && pnpm install)"
fi

step "all green"
