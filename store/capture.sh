#!/usr/bin/env bash
# Regenerate the cartridge artwork and native in-engine captures from the same binary.
set -euo pipefail
cd "$(dirname "$0")/.."
./scripts/dev.sh build
export PULSE_OUT=store
PULSE_SIZE=768x768 PULSE_CAPTURE=icon target/release/pulse-parade
PULSE_SIZE=1920x1080 PULSE_CAPTURE=cover target/release/pulse-parade
PULSE_SIZE=1024x768 PULSE_CAPTURE=matter-519,spectrum-2540,penguin-6422,home-0,dawn-1026,spectrum-9179,penguin-8103 target/release/pulse-parade
mv store/matter-519.png store/matter.png
mv store/spectrum-2540.png store/spectrum.png
mv store/penguin-6422.png store/penguin.png
PULSE_SIZE=1024x768 PULSE_PLANET=0 PULSE_TRACK=5 PULSE_CAPTURE=songs-5 target/release/pulse-parade
mv store/songs-5.png store/songs.png
PULSE_SIZE=1024x768 PULSE_PLANET=1 PULSE_TRACK=0 PULSE_CAPTURE=how-1 target/release/pulse-parade
mv store/how-1.png store/forms.png
PULSE_TRACK=81 PULSE_SIZE=1024x768 PULSE_CAPTURE=battle-4277 target/release/pulse-parade
mv store/battle-4277.png store/battle.png
mv store/home-0.png store/home.png
mv store/dawn-1026.png store/lanterns.png
mv store/spectrum-9179.png store/orbit.png
mv store/penguin-8103.png store/embrace.png
