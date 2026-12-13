# Pulse Parade · 音乐宇宙

A three-song, offline rhythm arcade for families on Gizlet OS. Race through a floating lab, ride a rainbow tunnel or lead a penguin dance crew. Each song takes about two minutes. The first release targets R36S and the Gizlet browser player. The GitHub repository publishes development builds from main and stable builds from tags.

## Development

Use Rust 1.88 or newer, CMake, Clang and a C compiler. On macOS install Xcode Command Line Tools and CMake. On Ubuntu install build-essential, cmake, libclang-dev, libgl1-mesa-dev, libx11-dev, libxcursor-dev, libxi-dev, libxinerama-dev and libxrandr-dev.
Run `./scripts/dev.sh run`, `./scripts/dev.sh build` and `./scripts/dev.sh test` for desktop development.
For `./scripts/dev.sh package` install Python 3.11+, Zig and the Rust aarch64-unknown-linux-gnu target. Point GIZLET_RAYLIB_LIB at the directory with Gizlet runtime 1's libraylib.so. For `./scripts/dev.sh web` activate Emscripten 7.0.1 and install Rust's wasm32-unknown-emscripten target.
The entry point is src/main.rs. gizlet.toml defines the cartridge.

## Controls

Use the D-pad to select and A to play. B goes back, Start pauses. The launcher controls the mapping. The desktop defaults are the arrow keys, Space, Backspace and P.

## Credits

Original code under MIT. The build adapts Gizlet's Overeaten integration. Its notice is in assets/licenses. Song recordings and licensed content retain their own terms.
