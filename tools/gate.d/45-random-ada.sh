# Ada: the random-input test reads a new table of this gate run. A missing table, tool or case fails.
set -eu
need() {
    command -v "$1" >/dev/null 2>&1 || { echo "MISSING TOOL: $1" >&2; exit 1; }
}
need python3
need gprbuild
WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' 0 HUP INT TERM
python3 -I tools/random_check.py --table "$WORK/random.tsv"
gprbuild -P ada/ricemath_constants.gpr -p -j2 -q
gprbuild -P ada/tests/ricemath_constants_tests.gpr -p -j2 -q
RICEMATH_RANDOM_TABLE="$WORK/random.tsv" RICEMATH_RANDOM_REQUIRED=1 target/ada/tests/random_check
