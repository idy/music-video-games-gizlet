# STEM Music Battle

An offline 3D rhythm game for Gizlet OS with 147 song battles and the three Lanterns classics. Setup, controls, and key files are in [README.md](README.md).

## Commands

Run these from the repository root. `./scripts/dev.sh test` must pass before each commit. Also run `./scripts/dev.sh package` after changing the build, packaging, assets, or `gizlet.toml`.

| Command | Does |
| --- | --- |
| `./scripts/dev.sh run` | Runs the desktop game |
| `./scripts/dev.sh build` | Builds the desktop game |
| `./scripts/dev.sh test` | Checks timing, charts and progression |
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

## Art and timing

All 147 full songs, the Lanterns score and all charts ship inside the cartridge. Do not fetch media at build or play time. `scripts/library.py` generates the catalog and battle charts from local audio. The 15 album systems use four-key battles against a local computer opponent. The Lanterns system reuses three songs for the classic games with synchronized lyrics.

The map opens with menu music. Changing planets or systems starts the selected song after the map settles. X starts, pauses or resumes the full track. Leaving the map ends playback.

Drive choreography, judgments and lyric highlighting from music time. Keep battle, classic solo and story records separate. Demos preserve manual scores. Benchmark dense sections before changing quality.

Run `python3 scripts/glyphs.py` after changing Chinese strings. Run `cargo fmt --check` and `cargo clippy --locked --all-targets` before release. Regenerate artwork via `./store/capture.sh`. See the README for the playback soak and for the distinction between desktop evidence and R36S measurements.

Test the four story scenes and three games in order, including the final lantern action, loss of focus and skipping. Changes to `scripts/score.py` require regenerating `assets/score` locally.
