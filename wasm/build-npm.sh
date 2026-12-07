#!/usr/bin/env bash
# Build the WebAssembly module and copy it with the licence files into wasm/js/ for `npm pack`.
# Extra arguments go to cargo (for example --offline). The copied files are git-ignored.
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cargo build --locked --release --target wasm32-unknown-unknown --manifest-path "$root/wasm/Cargo.toml" "$@"
target="${CARGO_TARGET_DIR:-$root/target}"
cp "$target/wasm32-unknown-unknown/release/ricemath_qinfo_wasm.wasm" "$root/wasm/js/qinfo.wasm"
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do cp "$root/$f" "$root/wasm/js/$f"; done
echo "wasm/js: qinfo.wasm LICENSE-MIT LICENSE-APACHE NOTICE copied"
