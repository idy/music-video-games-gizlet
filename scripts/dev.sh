#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
command=${1:-run}
if (($#)); then shift; fi
if [[ -z ${PYTHON:-} ]]; then
  for exe in python3 python3.14 python3.13 python3.12 python3.11; do
    if "$exe" -c 'import tomllib' &>/dev/null; then export PYTHON="$exe"; break; fi
  done
fi
case "$command" in
  run) exec cargo run --release --locked -- "$@" ;;
  test) exec cargo test --locked "$@" ;;
  build) exec cargo build --release --locked "$@" ;;
  package)
    if (($# == 0)); then set -- aarch64-unknown-linux-gnu; fi
    for target in "$@"; do
      case "$target" in
        aarch64-unknown-linux-gnu|wasm32-unknown-emscripten) ./scripts/package.sh "$PWD/dist/$target" "$target" ;;
        *) echo "Unsupported package target $target" >&2; exit 2 ;;
      esac
    done ;;
  web) exec bash scripts/web.sh ;;
  test-web)
    if [[ -z ${GIZLET_INPUT_SDK:-} ]]; then
      manifest=$(cargo metadata --locked --format-version=1 --filter-platform wasm32-unknown-emscripten | "${PYTHON:-python3}" -c \
        'import json, sys; print(next(p["manifest_path"] for p in json.load(sys.stdin)["packages"] if p["name"] == "gizlet-device-input"))')
      export GIZLET_INPUT_SDK="$(dirname "$manifest")/web/src"
    fi
    exec node web/playtest.mjs "$@" ;;
  *) echo "Usage: scripts/dev.sh run|test|build|package|web|test-web" >&2; exit 2 ;;
esac
