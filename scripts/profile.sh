#!/usr/bin/env bash
set -euo pipefail

# Профилирование под macOS через Xcode Instruments (Time Profiler),
# запускается напрямую через xctrace (входит в Xcode Command Line Tools).
cargo build --release

mkdir -p target/instruments
OUT="target/instruments/demo_$(date +%Y%m%d_%H%M%S).trace"
xcrun xctrace record --template "Time Profiler" --output "$OUT" --launch -- ./target/release/demo

echo "Trace saved to $OUT — open it with: open \"$OUT\""
