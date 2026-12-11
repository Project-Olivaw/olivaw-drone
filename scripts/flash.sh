#!/usr/bin/env bash
# Build drone-fw and flash it to the ESP32-S3 board over USB, then open the serial monitor.
#   ./scripts/flash.sh
# PROPELLERS OFF. This firmware has never run on the board until you have done docs/05.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
# shellcheck disable=SC1090
. "$HOME/export-esp.sh" 2>/dev/null || { echo "~/export-esp.sh not found: cargo install espup && espup install" >&2; exit 1; }

echo "==> PROPELLERS OFF? Battery switch within reach? (Ctrl-C to stop, Enter to go on)"
read -r _

echo "==> building drone-fw"
(cd "$ROOT/firmware/drone-fw" && cargo build --release)
exec espflash flash --chip esp32s3 --monitor "$ROOT/firmware/target-xtensa/xtensa-esp32s3-none-elf/release/drone-fw"
