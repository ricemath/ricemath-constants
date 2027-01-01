# New random inputs for the MATLAB and Octave package on each gate run.
set -eu
need() {
    command -v "$1" >/dev/null 2>&1 || { echo "MISSING TOOL: $1" >&2; exit 1; }
}
need python3
need octave
need mkoctfile
WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' 0 HUP INT TERM
python3 -I tools/random_check.py --table "$WORK/random.tsv"
octave --no-gui --norc --eval "addpath('$PWD/matlab'); build('$PWD/target/debug/libricemath_constants_capi.a', '$WORK')" >/dev/null
RICEMATH_RANDOM_TABLE="$WORK/random.tsv" RICEMATH_RANDOM_REQUIRED=1 RICEMATH_ROOT="$PWD" \
    octave --no-gui --norc --eval "addpath('$WORK'); addpath('$PWD/matlab'); addpath('$PWD/matlab/tests'); test_random()"
