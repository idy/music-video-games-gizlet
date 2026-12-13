# Pulse Parade · 音乐宇宙

[Play in the browser](https://gizlet.io/play/github.com/idy/music-video-games-gizlet) · [Get the Gizlet OS cartridge](https://gizlet.io/github.com/idy/music-video-games-gizlet) · [Releases](https://github.com/idy/music-video-games-gizlet/releases)

![Two runners holding hands at sunrise](store/cover.png)

Three English songs, three little worlds, one offline rhythm arcade. Families can play a song in two to three minutes, sing along word by word and try to improve their best score. Every model, camera move and impact is rendered live. The cartridge carries all three Opus recordings and charts.

| Matter Run | Spectrum Slide | Penguin Party |
| --- | --- | --- |
| ![An ice runner smashing a wall](store/matter.png) | ![A photon pilot in the light tunnel](store/spectrum.png) | ![Penguins dancing on the ice](store/penguin.png) |
| Change form and time an action at 66 gates. | Carve through 16 lanes and 23 gates across seven bands of light. | Land 207 notes, bring in the crew and freeze on cue. |

## Lanterns · 灯火之旅

Press **Start on the track screen** for a continuous eight-minute journey. Two paper lanterns drift apart. Run beside a golden partner, steer into an orbital sunrise and find your crew again on the ice. Watch for the prompt to send your own lantern with **A**. Four original, real-time scenes share a piano theme. Between them, instruments enter at the bridge and final bars of each recording.

The story replenishes an empty gauge so a missed cue never cuts a chapter short. Its combined best score stays separate from the single-song records. During a cinematic, Start skips and B returns to track select. During a song, Start opens the pause menu.

| On the river | Beyond the tunnel | Back together |
| --- | --- | --- |
| ![Paper lights](store/lanterns.png) | ![Orbit](store/orbit.png) | ![An embrace](store/embrace.png) |

## Play

Choose a song and open its guide. Press A again to play, or Y to see a demonstration. Only manual runs record best scores. Use X from the song screen to adjust sound and chart delay. Positive delay moves the notes and judgments later. In the timing row, Left and Right adjust by 10 ms and A resets the delay. Press B or Start to save and return.

| Gizlet | Default keyboard | Action |
| --- | --- | --- |
| D-pad | Arrows or WASD | Choose a song or menu item. In Matter Run, Left selects ice, Down water, Up vapor and Right plasma. In Spectrum Slide tap Left or Right to change lane, or hold to steer. In Penguin Party Left flaps. |
| A | Space, Enter or K | Confirm, send a lantern, smash, slide, jump, charge a ring or clap |
| B | Backspace or J | Back, open the pause menu or return to play |
| L1 / R1 | Q / E | Previous / next song or left / right foot |
| X / Y | I / U | Settings from track select / demo from the guide |
| Select / Start | O / P | Switch language / start Lanterns from track select, skip a scene, pause or resume |

The left stick also navigates and steers. Controls use [gizlet/device-input](https://github.com/gizlet/device-input), including Launcher mappings and A/B swap. The interface follows GIZLET_LANG on first launch. Progress is stored under GIZLET_SAVE_DIR, locally in save/ on desktop, or through the web player's profile bridge.

## Build

Use Rust 1.88 or newer, CMake, Clang, Git, Python 3.11+ and a C compiler. On macOS install Xcode Command Line Tools and CMake. On Ubuntu install build-essential, cmake, libclang-dev, libgl1-mesa-dev, libx11-dev, libxcursor-dev, libxi-dev, libxinerama-dev and libxrandr-dev.

```sh
./scripts/dev.sh test
./scripts/dev.sh build
./scripts/dev.sh run
```

For the Gizlet OS Runtime 1 handheld build, install Zig 0.17.1 and run `rustup target add aarch64-unknown-linux-gnu`. Set GIZLET_RAYLIB_LIB to the directory that contains Gizlet OS's DRM libraylib.so. The Store workflow pins a Gizlet OS revision and builds its library with `bazel build --config=r36s //runtime:raylib`. Then run `./scripts/dev.sh package`. Set PYTHON if your default interpreter lacks tomllib.

For a web cartridge, activate Emscripten 7.0.1, install Node.js and run the following commands.

```sh
rustup target add wasm32-unknown-emscripten
npm ci --prefix web
web/node_modules/.bin/playwright install chromium
./scripts/dev.sh package wasm32-unknown-emscripten
./scripts/dev.sh test-web
```

`./scripts/dev.sh web` builds dist/web without packaging. The player provides its control SDK at /sdk/input/1.js. Local tests mount that path from Cargo.lock's device-input checkout and verify both standalone and sandboxed input, audio, storage and pause. The game loads media exclusively from its own assets.

## Architecture and validation

- src/main.rs and src/app.rs handle lifecycle, controls, settings and saves. src/arcade.rs coordinates the three independent games in src/matter, src/spectrum and src/penguin.
- src/sound.rs decodes Opus ahead of the callback, trims encoder delay and mixes synthesized percussion and pitched feedback. The song clock follows consumed PCM frames. src/game.rs interpolates real beat intervals and reads the aligned words in assets/charts.
- src/film.rs stages four shots on a river. scripts/score.py synthesizes the score. To regenerate the shipped music, install FFmpeg with libopus and run `uv run --with numpy --with scipy python scripts/score.py`.
- src/stage.rs streams geometry through four rotating GPU buffers. The GLSL pair shades toys and renders additive halos. src/lobby.rs and src/hud.rs draw the album, transport, results and lyrics.
- After changing translated strings, run `python3 scripts/glyphs.py`. Run `./store/capture.sh` to regenerate the icon, cover and screenshots from live scenes.
- Run `PULSE_NO_MSAA=1 PULSE_SIZE=640x480 PULSE_BENCH=600 ./scripts/dev.sh run` for an uncapped scene benchmark. Use `PULSE_SIZE=640x480 PULSE_SOAK=1 ./scripts/dev.sh run` for all songs at normal speed with the sound output muted after mixing. This reports frame times, cursor drift against elapsed time and buffer underruns. Desktop numbers do not measure physical speaker latency or the handheld GPU.
- On a handheld, verify an offline launch, speaker timing, both shoulder chords, focus loss, saved progress and return to the Launcher. The same handheld package supports 640×480 and 1024×768 displays.

The GitHub Store workflow publishes a development build on pushes to main. Tags matching the version in gizlet.toml, such as v0.1.0, publish the stable channel.

## Credits

Original code and procedural artwork by idy under [MIT](LICENSE). Music and lyrics from Haivivi Library retain their own rights. Song timing data is adapted from GizClaw Music Video Games under BSD-3-Clause. See [asset credits](ASSETS.md) and [notices](assets/licenses).
