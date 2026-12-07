#!/usr/bin/env bash
# Fill wasm/js/ for `npm pack` and `npm publish`: build the WebAssembly module, then copy it and the
# licence files next to the wrapper. The copied files are git-ignored; never commit them.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
cargo build --release --locked --manifest-path wasm/Cargo.toml --target wasm32-unknown-unknown
target_dir="${CARGO_TARGET_DIR:-$root/target}"
cp "$target_dir/wasm32-unknown-unknown/release/ricemath_elliptic_modular_wasm.wasm" wasm/js/elliptic-modular.wasm
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
echo "build-npm: wasm/js/ is ready for npm pack"
