# STEM Music Battle

An offline 3D rhythm game for Gizlet OS. Version 0.1.9 has four game planets, 147 full songs and 588 playable combinations. Setup, controls and key files are in [README.md](README.md).

## Commands

Run these from the repository root. `./scripts/dev.sh test` must pass before each commit. Also run `./scripts/dev.sh package` after changing the build, packaging, assets, or `gizlet.toml`.

| Command | Does |
| --- | --- |
| `./scripts/dev.sh run` | Runs the desktop game |
| `./scripts/dev.sh build` | Builds the desktop game |
| `./scripts/dev.sh test` | Checks timing, charts and progression |
| `./scripts/dev.sh web` | Builds the browser game under `dist/web/` |
| `./scripts/dev.sh test-web` | Checks the standalone and sandboxed browser builds |
| `./scripts/dev.sh package` | Writes the `.gzl` packages declared in `gizlet.toml` to `dist/` |

## Gizlet rules

- `gizlet.toml` describes the app for the Store and devices, as the [format specification](https://github.com/gizlet/gizlet/blob/main/docs/gizlet-toml.md) defines. Preserve the package ID `io.github.idy.pulse-parade`, executable `pulse-parade`, package targets and existing save keys and layout across upgrades.
- Every push to `main` publishes the development release `<version>-dev.<run number>` through CI, to the Store's dev channel. The tag `v<version>` on a commit in `main` publishes the stable release. After that release, open a pull request that raises `version`. Keep `version` plain, without a `-` or `+` suffix, and change it only after a stable release or for an agreed release.
- Design for the R36S's D-pad, A, and B on every screen, with keyboard equivalents on desktop. Lay out from the screen's actual size, never a fixed resolution. The same package runs on the R36S (640×480), the R36MAX2 (1024×768) and desktop windows of any size, so check at least 640×480, 1024×768 and a resized desktop window. Confirm and back follow the Launcher's A/B setting in `GIZLET_SWAP_AB`.
- Read the keyboard and controllers through gizlet/device-input (gizlet/skill's `references/desktop-input.md`), which applies the player's mapping everywhere. Do not add a key table of the app's own, and do not read keys in the browser build.
- Keep the web build (`./scripts/dev.sh web`) working, so the app can be played at gizlet.io before installing.
- Keep personal state under `GIZLET_SAVE_DIR`. Public resources may use `GIZLET_SHARED_DIR` when available. Choose localized text from `GIZLET_LANG`.
- Ship only code and assets the project may redistribute. Record each third-party asset in `ASSETS.md` and keep the license notices of copied code.
- Keep `README.md` and this file current when commands, controls, structure, or rules change.

Started with [gizlet/skill](https://github.com/gizlet/skill) at 80a952f653df8349f39c9d5e82708fe6daf32ca2. Use its migration guide to adopt newer conventions.

## Planets, songs and saves

The stable mode order is Rhythm Battle, Matter Run, Spectrum Slide and Penguin Party. Keep the mode index independent of the song index. Each planet offers the same 147 recordings across 15 albums. `src/library.rs` reserves system 0 for the Lanterns trio. Album browsing starts at system 1.

- On the map, label the current game once beneath its planet. Keep the adjacent planets visible as directional cues. Home uses Left / Right or L1 / R1 to change planets, A to open Songs, Y for settings, Select for language and Start for Lanterns.
- Songs uses Up / Down with hold repeat to select a track, Left / Right or L1 / R1 to switch albums, and Y to toggle between album order and all songs ranked by challenge. Start launches the song, A opens its guide and B returns Home. The guide uses A to play, Y for a demo and B to return to Songs.
- On Home and Songs, X plays, pauses or resumes the full recording. Switching selections starts playback after a short delay. A paused song keeps its position and silences the menu theme.
- Keep the last song per planet and a separate best score per game and song pair. Preserve the old battle and original adventure scores during save migration. Keep the Lanterns total separate. Demos must leave records untouched.

Rhythm Battle and Penguin Party use X in the guide to toggle unscored rehearsal with the selected track. During rehearsal A is a playable pad and Start starts a fresh run. In Spectrum Slide the guide accepts steering input. In the Matter guide the D-pad previews each shape without changing the starting state. Runs start as water. Preserve the four controls and music-clock scoring when changing the mesh in `src/matter/runner/body.rs`. Regular runs have one player. The gold companion appears only in Lanterns. Check both settled and changing forms with `PULSE_PLANET=1 PULSE_TRACK=0 PULSE_CAPTURE=how-0-zh,how-1-zh,how-2-zh,how-3-zh,how-4-zh,how-5-zh,how-6-zh,how-7-zh` in handheld mode. The first four show ice, water, vapor and plasma. The next four show the halfway poses.

## Art and timing

All recordings, the Lanterns score and all source charts ship inside the cartridge. Do not fetch media at build or play time. `scripts/library.py` generates the catalog and four-lane charts from local audio. `src/library.rs` selects an arrangement for each pairing. The original songs for Matter Run, Spectrum Slide and Penguin Party keep their hand-authored charts and word cues. Keep the Freeze and rapid-tap sections exclusive to the original Penguin Step Party pairing. Other pairings use each song’s measured beats and accents.

Derive the one-to-five-star ratings from each mode’s own arrangements. Refresh the packaged table with `PULSE_WRITE_RATINGS=1 cargo test --locked packaged_ratings_match_all_charts` after chart or rating changes. A normal test run recomputes it and checks for drift. Never scan the whole catalogue from the song picker. The score reflects action density, short bursts and mode-specific demands such as direction changes, form changes and chords. Keep the challenge list ordered from easiest to hardest within the current mode. Drive choreography, judgments and lyric highlighting from music time. Benchmark dense sections before changing quality.

Keep Spectrum Slide’s player a continuous beam of uniform screen width in the guide, tunnel, orbit and results. Use steering history for the curve and pulse only the glow. Both ends must match the width of the line. When changing the tunnel, check `PULSE_CAPTURE=spectrum-1900-zh,spectrum-2559-zh,spectrum-7830-zh,spectrum-8860-zh,spectrum-9179-zh` for the spectrum, gate, night sky, opening hull and sunrise. Penguin Party samples the same CC0 head and body profiles for all three dancers. The optional offline import command is documented in [ASSETS.md](ASSETS.md).

On handhelds keep 3D in one 512×384 offscreen pass before the full-size HUD. The slow planet backdrop in Songs can be reused, while input, controls, notes and judgments update every frame. To check that path on desktop, set `PULSE_HANDHELD=1`. Native preview loading must be cancellable, with no SD access in the mixer or a thread per selection. Keep the browser build single-threaded.

Run `python3 scripts/glyphs.py` after changing Chinese strings. Run `cargo fmt --check` and `cargo clippy --locked --all-targets` before release. Regenerate artwork via `./store/capture.sh`, including `store/songs.png` for the song picker. See the README for the full catalog decode, playback soak and the distinction between desktop evidence and R36S measurements.

Test the four story scenes and three games in order, including the final lantern action, loss of focus and skipping. Changes to `scripts/score.py` require regenerating `assets/score` locally.
