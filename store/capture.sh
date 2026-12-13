#!/usr/bin/env bash
# Regenerate the cartridge artwork and native in-engine captures from the same binary.
set -euo pipefail
cd "$(dirname "$0")/.."
./scripts/dev.sh build
export PULSE_OUT=store
PULSE_SIZE=768x768 PULSE_CAPTURE=icon target/release/pulse-parade
PULSE_SIZE=1920x1080 PULSE_CAPTURE=cover target/release/pulse-parade
PULSE_SIZE=1024x768 PULSE_CAPTURE=matter-519,spectrum-8768,penguin-2744,matter-1343,home-0 target/release/pulse-parade
mv store/matter-519.png store/matter.png
mv store/spectrum-8768.png store/spectrum.png
mv store/penguin-2744.png store/penguin.png
mv store/matter-1343.png store/vapor.png
mv store/home-0.png store/home.png
