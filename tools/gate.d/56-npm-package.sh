#!/bin/sh
# Verify the archive that a JavaScript user installs, including its Wasm module.
set -eu
cd "$(dirname "$0")/../.."
bash wasm/build-npm.sh
mkdir -p target
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-constants-wasm --example rust_results > target/npm-rust-results.tsv
RICEMATH_CONSTANTS_RESULTS="$PWD/target/npm-rust-results.tsv" node --test wasm/js/test/package.mjs
