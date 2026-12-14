# STEM Music Battle · 科学音乐对战

[Play in the browser](https://gizlet.io/play/github.com/idy/music-video-games-gizlet) · [Get the Gizlet OS cartridge](https://gizlet.io/github.com/idy/music-video-games-gizlet) · [Releases](https://github.com/idy/music-video-games-gizlet/releases)

![STEM Music Battle](store/cover.png)

**Pick a game, then pick a song.** Each of the four planets has its own way to play all 147 songs. That gives you **588 combinations** on one offline cartridge. The 15 albums include 105 songs in English and 42 in Chinese.

| Home · Choose a game | Songs · Choose a recording |
| --- | --- |
| ![The four game planets](store/home.png) | ![Song picker with difficulty ratings](store/songs.png) |

## The four planets

| Rhythm Battle | Matter Run |
| --- | --- |
| ![Four lanes against a computer opponent](store/battle.png) | ![An ice runner breaking through a gate](store/matter.png) |
| Outscore a computer rival on your device. From left to right, the lanes use **L1, Left, A, R1**. Press both buttons together for a chord. | Pick the right form for each gate, then hit **A** on the beat. **Left** selects ice, **Down** water, **Up** vapor and **Right** plasma. |
| **Spectrum Slide** | **Penguin Party** |
| ![A light beam passing observation windows and spectrum meters](store/spectrum.png) | ![A penguin in headphones leading two friends on the ice](store/penguin.png) |
| Tap **Left / Right** to change lanes or hold to steer. Collect stars and aim for the gaps in the gates. | Step with **L1 / R1**, flap with **Left** and clap with **A**. Land paired notes together and keep hitting cues to grow your dance crew. |

## Try the controls before a run

Press **A** on a song to open its guide. In Rhythm Battle and Penguin Party, press **X** to rehearse with the selected recording. Use **L1, Left, A, R1** to try the instruments or dance moves. Both buttons of a chord light at once. Press **Start** for a scored run from the beginning or **X** to end practice. In Spectrum Slide the guide lets you steer a beam of light left and right with the D-pad. Practice never updates a record or consumes a note from the next run.

## Four bodies, four moves

![Live Matter Run guide and interactive form preview](store/forms.png)

On the Matter Run guide, tap a direction to try the four 3D forms. The guide cycles until you choose one. Press **A** to start a run as water. In play the left indicator shows your current body and the right shows the next gate. Press **A** on the beat to act.

| Direction | Form | Action |
| --- | --- | --- |
| Left | Ice block | Lunge into an ice wall to break it |
| Down | Water droplet | Flatten into a stream under the pipe |
| Up | Vapor cloud | Leap over the hurdle on two jets of steam |
| Right | Plasma orb | Discharge through the electric hoop |

Run solo with any of the 147 songs. In the Lanterns story a golden companion joins you at the beginning and the end. The same four shapes face the camera for the guide and turn down the course for play.

## Choose a song

1. On **Home**, press **Left / Right** or **L1 / R1** to pick a planet. Press **A** to open **Songs**. Each planet remembers its last selection.
2. In **Songs**, use **Up / Down** to move through the list. Hold to scroll. **Left / Right** or **L1 / R1** switches albums and returns to album order.
3. Press **Y** to see all 147 songs from easiest to hardest for this game. Press **Y** again to return to the selected song’s album.
4. Press **Start** to play immediately, or **A** to open the guide. In the guide, **A** starts a round, **Y** shows a demo and **B** returns to Songs. From Songs, **B** returns Home.

**Listening.** The game opens with menu music. Changing planets, albums or songs starts the new selection once you stop scrolling. On Home and Songs, **X** plays the full song, pauses it or resumes where you stopped.

**Difficulty.** One to five stars compare songs **within the selected game**. The rating accounts for the number of actions per second and the busiest four-second passages. Depending on the game, it also weighs chords, repeated taps, changes of form, steering distance and reversals. A song that feels easy to glide through can be a tough four-key battle.

## The original routines and Lanterns

Three pairings keep their hand-authored charts and choreography timed to the words. For every other combination the game uses beats and accents measured from the recording. For example, the call to **Freeze** belongs to the original *Penguin Step Party* routine. Other songs on Penguin Party keep the dance going through that part of the track.

| Planet | Original song | Album |
| --- | --- | --- |
| Matter Run | *Solid, Liquid, Gas, Plasma* | STEM Institute |
| Spectrum Slide | *Slide Down the Spectrum* | STEM Institute |
| Penguin Party | *Penguin Step Party* | Animal Moves |

Press **Start on Home** to follow two paper lanterns through all three original routines in an eight-minute story. The energy gauge refills if you run out. During a scene, **Start** skips ahead and **B** returns Home. When the boats meet, press **A** at the prompt to send your lantern.

| On the river | Beyond the tunnel | Back together |
| --- | --- | --- |
| ![Paper lights](store/lanterns.png) | ![Orbit](store/orbit.png) | ![An embrace](store/embrace.png) |

## Controls and saves

| Gizlet | Default keyboard | Action |
| --- | --- | --- |
| D-pad | Arrows or WASD | Navigate, change form, steer or use the second lane |
| L1 / R1 | Q / E | Change planets or albums, hit the outer lanes or step |
| A | Space, Enter or K | Confirm, act on the beat, clap or send a lantern |
| B | Backspace or J | Go back or pause during play |
| X | I | Play, pause or resume the selected song on Home or Songs |
| Y | U | Open settings on Home, change the order in Songs or watch a demo from the guide |
| Select | O | Switch the interface language on Home |
| Start | P | Start Lanterns on Home, play immediately from Songs, skip a story scene or pause and resume during play |

The left stick also navigates and steers. Open settings with **Y** on Home to toggle sound or adjust timing. On the timing row, **Left / Right** changes the delay in 10 ms steps and **A** resets it. Positive delay moves notes and judgments later. **B** or **Start** saves and returns.

Each game and song pairing has its own best score. Lanterns saves a separate story total. Demos leave all records untouched. Controls use [gizlet/device-input](https://github.com/gizlet/device-input), including Launcher mappings and A/B swap. The first launch uses `GIZLET_LANG`. Progress lives under `GIZLET_SAVE_DIR`, in `save/` on desktop or in the web player’s profile.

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

- `src/main.rs` and `src/app.rs` handle lifecycle, controls, settings and saves. `src/atlas.rs` draws the planets and song picker. `src/library.rs` selects each arrangement and reads the small built-in `src/ratings.json` difficulty table. Opening a planet does not scan the song files. After changing charts or rating rules run `PULSE_WRITE_RATINGS=1 cargo test --locked packaged_ratings_match_all_charts` and commit the refreshed table. The test suite checks it against all 588 arrangements.
- `src/arcade.rs` routes play to `src/battle.rs`, `src/matter.rs`, `src/spectrum.rs` and `src/penguin.rs`. `src/game.rs` reads the three original charts and lyrics from `assets/charts`. `src/sound.rs` decodes Opus ahead of the audio callback and tracks song time from consumed PCM frames. A single native worker prepares the selected preview, loading its chart and compressed recording from the cartridge. Only the last selection can start playing. Starting after an audition reuses those bytes. Web playback uses the preloaded in-memory files.
- `src/spectrum/photon.rs` draws one continuous beam using 400 ms of steering history. Its width stays constant on screen through turns and the sunrise. The windows, instrument decks and distant star field in `src/spectrum/tunnel/` follow the song clock. The renderer skips off-camera bays and simplifies the distant walls. `src/penguin/sculpt.rs` animates the three dancers using [locally resampled CC0 model data](ASSETS.md).
- `src/stage.rs` shares vertices through 16-bit index buffers and rotates upload buffers. Handhelds render 3D at 512×384, then draw text and controls at panel resolution. Only the planet backdrop behind Songs is refreshed at 15 Hz. The game and controls still target 60 Hz. `src/lobby.rs` and `src/hud.rs` draw menus, results and in-game overlays. `src/film.rs` stages the four Lanterns scenes.
- The catalog, four-lane charts and recordings ship with the game. Each adventure adapts the four-lane charts at runtime for its other 146 songs. To regenerate them from an authorized local copy of the Haivivi Music folder, install FFmpeg with libopus and run `uv run --with numpy --with scipy python scripts/library.py PATH/TO/Music`. The script tracks beats and musical accents, writes `assets/library.json` and prepares charts and audio in `assets/tracks/`. The three classics reuse their existing audio and beat grids.
- Regenerate the Lanterns score with `uv run --with numpy --with scipy python scripts/score.py`. After changing Chinese strings, run `python3 scripts/glyphs.py`. Run `./store/capture.sh` for fresh artwork and screenshots.
- Run `cargo fmt --check` and `cargo clippy --locked --all-targets`. For a full decode of the 144 additional recordings, run `cargo test --release --locked full_catalog_decode -- --ignored`. Check the packaged files and hashes with `python3 scripts/verify.py` after building the cartridges.
- Use `PULSE_HANDHELD=1 PULSE_SIZE=640x480 PULSE_BENCH=600 ./scripts/dev.sh run` for uncapped scene timings. Use `PULSE_SIZE=640x480 PULSE_SOAK=1 ./scripts/dev.sh run` for normal-speed playback of the three classics with output muted after mixing. The soak reports frame times, clock drift and audio underruns.
- Check offline launch, speaker timing, shoulder chords, focus changes, saves and Launcher return on a handheld. Desktop timings cannot establish handheld latency or GPU performance. The same package supports 640×480 and 1024×768.

Pushes to `main` publish development builds. Tags matching the version in `gizlet.toml` publish to the stable channel.

## Credits

Original code, procedural artwork and the Lanterns score by idy are licensed under [MIT](LICENSE). The Haivivi Library recordings and lyrics remain under their respective owners’ rights. The three classic charts use timing data adapted from GizClaw Music Video Games under BSD-3-Clause. See [asset credits](ASSETS.md) and [notices](assets/licenses).
