# STEM Music Battle · 科学音乐对战

[Play in the browser](https://gizlet.io/play/github.com/idy/music-video-games-gizlet) · [Get the Gizlet OS cartridge](https://gizlet.io/github.com/idy/music-video-games-gizlet) · [Releases](https://github.com/idy/music-video-games-gizlet/releases)

![STEM Music Battle](store/cover.png)

Fly to a song planet and challenge the computer to a four-key rhythm battle. The offline cartridge includes **147 full songs** across 15 albums, with 105 in English and 42 in Chinese. Start with *Binary Boogie* in STEM Institute, try *月亮变变变* in 科学儿歌, or wind down with *One More Hug*.

| Explore the 3D map | Beat the computer's score |
| --- | --- |
| ![Song planets on the star map](store/home.png) | ![Four-key rhythm battle](store/battle.png) |

## Pick a song

1. Use **Up / Down** or **L1 / R1** to switch between 16 systems. Each album has its own system, including the 25 songs of STEM Institute. The extra **Lanterns** system brings back the three classic games.
2. Press **Left / Right** to change planets. The map opens with menu music. Press **X** to hear the current song, or switch planets or systems to start the new song automatically once the map settles. You can listen to the full track. X pauses and resumes playback.
3. Press **A** to fly to the planet and open its guide. Leaving the map stops the song. Press **A** again to play, **Y** to watch a demo or **B** to return to the map.

Every song in the 15 albums has a battle chart. Match the four lanes with **L1, Left, A, R1** and hit paired notes together. The opponent runs on your device. Battle scores, classic solo scores and the Lanterns story total have separate records. Demos leave your records untouched.

## Lanterns · 灯火之旅

Choose a planet in Lanterns to play a classic with word-by-word lyrics. To battle on the same recording, find it in its original album.

| Matter Run | Spectrum Slide | Penguin Party |
| --- | --- | --- |
| ![An ice runner smashing a wall](store/matter.png) | ![A glider in the light tunnel](store/spectrum.png) | ![Penguins dancing on the ice](store/penguin.png) |
| Change form at 66 gates. Left selects ice, Down water, Up vapor and Right plasma. Time A at each gate. | Tap Left or Right to change lanes or hold to steer. Catch stars and slip through the gaps in 23 gates. | Step with L1 and R1, flap with Left and clap with A. Hit paired notes together and stop on Freeze. |
| *Solid, Liquid, Gas, Plasma* · STEM Institute | *Slide Down the Spectrum* · STEM Institute | *Penguin Step Party* · Animal Moves |

Press **Start on the map** to follow two paper lanterns through all three songs in an eight-minute story. An empty gauge refills so you can reach the reunion. During a scene, Start skips and B returns to the map. At the final prompt, press A to send your lantern.

| On the river | Beyond the tunnel | Back together |
| --- | --- | --- |
| ![Paper lights](store/lanterns.png) | ![Orbit](store/orbit.png) | ![An embrace](store/embrace.png) |

## Controls and saves

| Gizlet | Default keyboard | Action |
| --- | --- | --- |
| D-pad | Arrows or WASD | Navigate the map and menus. Left is the second battle lane. |
| L1 / R1 | Q / E | Switch systems or play the outer battle lanes |
| A | Space, Enter or K | Confirm or play the third battle lane |
| B | Backspace or J | Go back or open the pause menu |
| X / Y | I / U | X plays, pauses or resumes the map song. Y opens settings on the map or plays a demo from the guide. |
| Select / Start | O / P | Change language / start Lanterns on the map. Start pauses or resumes a song. |

The left stick also navigates and steers. In settings, Left and Right adjust chart delay in 10 ms steps and A resets it. Positive delay moves notes and judgments later. B or Start saves and returns.

Controls use [gizlet/device-input](https://github.com/gizlet/device-input), including Launcher mappings and A/B swap. The interface follows `GIZLET_LANG` on first launch. Progress lives under `GIZLET_SAVE_DIR`, in `save/` on desktop or in the web player's profile.

Upgrading from Pulse Parade keeps your saves. The package ID remains `io.github.idy.pulse-parade`, the executable is `pulse-parade` and the web save key remains `io.github.idy.pulse-parade.progress.v1`.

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

`./scripts/dev.sh web` builds dist/web without packaging. The player provides its control SDK at /sdk/input/1.js. Local tests mount that path from Cargo.lock's device-input checkout and verify both standalone and sandboxed input, audio, storage, planet selection, automatic song playback and pause. The game loads media exclusively from its own assets.

## Architecture and validation

- `src/main.rs` and `src/app.rs` handle lifecycle, controls, settings and saves. `src/atlas.rs` draws the planet map, `src/library.rs` loads the catalog and `src/battle.rs` runs four-key matches.
- `src/arcade.rs` coordinates the classic games. `src/game.rs` reads their timing and lyrics from `assets/charts`. `src/sound.rs` decodes Opus ahead of the audio callback and tracks song time from consumed PCM frames.
- `src/stage.rs` streams 3D geometry through rotating GPU buffers. `src/lobby.rs` and `src/hud.rs` draw menus, results and in-game overlays. `src/film.rs` stages the four Lanterns scenes.
- The catalog and battle charts ship with the game. To regenerate them from an authorized local copy of the Haivivi Music folder, install FFmpeg with libopus and run `uv run --with numpy --with scipy python scripts/library.py PATH/TO/Music`. The script tracks beats and musical accents, writes `assets/library.json` and prepares charts and audio in `assets/tracks/`. The three classics reuse their existing audio and beat grids.
- Regenerate the Lanterns score with `uv run --with numpy --with scipy python scripts/score.py`. After changing Chinese strings, run `python3 scripts/glyphs.py`. Run `./store/capture.sh` for fresh artwork and screenshots.
- Use `PULSE_NO_MSAA=1 PULSE_SIZE=640x480 PULSE_BENCH=600 ./scripts/dev.sh run` for uncapped scene timings. Use `PULSE_SIZE=640x480 PULSE_SOAK=1 ./scripts/dev.sh run` for normal-speed playback of the three classics with output muted after mixing. The soak reports frame times, clock drift and audio underruns.
- Check offline launch, speaker timing, shoulder chords, focus changes, saves and Launcher return on a handheld. Desktop timings cannot establish handheld latency or GPU performance. The same package supports 640×480 and 1024×768.

Pushes to `main` publish development builds. Tags matching the version in `gizlet.toml` publish to the stable channel.

## Credits

Original code and procedural artwork by idy under [MIT](LICENSE). Music and lyrics from Haivivi Library retain their own rights. The three classic charts use timing data adapted from GizClaw Music Video Games under BSD-3-Clause. See [asset credits](ASSETS.md) and [notices](assets/licenses).
