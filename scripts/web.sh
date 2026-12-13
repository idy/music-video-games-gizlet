#!/usr/bin/env bash
set -euo pipefail
: "${EMSDK:?Activate Emscripten 7.0.1 with emsdk_env.sh first}"
target=wasm32-unknown-emscripten
sysroot="$EMSDK/upstream/emscripten/cache/sysroot"
export CMAKE_TOOLCHAIN_FILE_wasm32_unknown_emscripten="$EMSDK/upstream/emscripten/cmake/Modules/Platform/Emscripten.cmake"
export BINDGEN_EXTRA_CLANG_ARGS_wasm32_unknown_emscripten="--sysroot=$sysroot"
export EMCC_CFLAGS="-sUSE_GLFW=3"
mkdir -p dist/web
# The controls come from gizlet-input on the page, through gizlet-device-input's emscripten library.
device_input=$(cargo metadata --locked --format-version=1 --filter-platform "$target" | "${PYTHON:-python3}" -c \
  'import json, sys; print(next(p["manifest_path"] for p in json.load(sys.stdin)["packages"] if p["name"] == "gizlet-device-input"))')
device_input=$(dirname "$device_input")
cargo rustc --release --locked --target "$target" --bin pulse-parade -- \
  -C link-arg=--js-library -C "link-arg=$PWD/web/saves.js" \
  -C link-arg=--js-library -C "link-arg=$device_input/web/src/emscripten.js" \
  -C link-arg=-sASYNCIFY -C link-arg=-sASYNCIFY_STACK_SIZE=131072 \
  -C link-arg=-sALLOW_MEMORY_GROWTH=1 -C link-arg=-sSTACK_SIZE=4194304 \
  -C link-arg=-sGL_ENABLE_GET_PROC_ADDRESS=1 -C link-arg=-sUSE_GLFW=3 \
  -C link-arg=--preload-file -C link-arg=assets@/assets
cp "target/$target/release/pulse_parade.wasm" dist/web/
cp "target/$target/release/pulse-parade.js" dist/web/game.js
# Cargo can retain sidecar files from earlier builds in sibling target trees.
# Use the .data emitted next to the exact JavaScript launcher we just built.
"${PYTHON:-python3}" - "target/$target/release" <<'CHECK'
from pathlib import Path
from shutil import copyfile
import sys
root = Path(sys.argv[1])
launcher = Path("dist/web/game.js").read_bytes()
matches = []
for f in root.rglob("pulse_parade.data"):
    sibling = f.with_suffix(".js")
    if sibling.is_file() and sibling.read_bytes() == launcher:
        matches.append(f)
if not matches:
    raise SystemExit("No matching Emscripten preload data for game.js")
data = max(matches, key=lambda p: p.stat().st_mtime_ns)
copyfile(data, "dist/web/pulse_parade.data")
CHECK
cp web/{player.js,handheld.js,handheld.css,index.html} dist/web/
mkdir -p dist/web/licenses
cp LICENSE assets/licenses/* dist/web/licenses/
