# Swift package: a new random table on each gate run; the test of swift/ calls each function of the table that it has.
set -eu
need() {
    command -v "$1" >/dev/null 2>&1 || { echo "MISSING TOOL: $1" >&2; exit 1; }
}
need python3
need cargo
need swift
python3 -I tools/gen_swift.py --check
WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' 0 HUP INT TERM
ROOT=$PWD
nice -n 10 cargo build --release --offline --locked -j 2 -p ricemath-constants-capi
python3 -I tools/random_check.py --library target/release/libricemath_constants_capi.so --table "$WORK/random.tsv"
test -s "$WORK/random.tsv" || { echo "random check (swift): table has no case" >&2; exit 1; }
LINK="-Xlinker -L -Xlinker $ROOT/target/release -Xlinker -rpath -Xlinker $ROOT/target/release"
# shellcheck disable=SC2086
RICEMATH_RANDOM_TABLE="$WORK/random.tsv" RICEMATH_RANDOM_REQUIRED=1 \
    swift test --package-path swift --scratch-path "$ROOT/target/swift" --filter RandomInputTests \
    -Xswiftc -warnings-as-errors $LINK
