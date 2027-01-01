#!/usr/bin/env bash
# Build the Wasm module and copy the licence files into @ricemath/constants.
# Usage: bash wasm/build-npm.sh [extra cargo arguments]
set -euo pipefail
cd "$(dirname "$0")/.."
nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown --manifest-path wasm/Cargo.toml "$@"
cp target/wasm32-unknown-unknown/release/ricemath_constants_wasm.wasm wasm/js/constants.wasm
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
echo 'wasm/build-npm.sh: wrote constants.wasm and licence files in wasm/js/'
