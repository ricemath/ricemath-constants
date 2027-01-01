# COBOL: stored-value checks of the _f32 forms, and the random-input test on a new table.
set -eu
need() {
    command -v "$1" >/dev/null 2>&1 || { echo "MISSING TOOL: $1" >&2; exit 1; }
}
need python3
need cobc
WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' 0 HUP INT TERM
LIB=target/debug/libricemath_constants_capi.a
for prog in forms random; do
    cobc -x -free -fstatic-call -Wall -I cobol/copy -o "$WORK/$prog" "cobol/tests/$prog.cob" \
        "$LIB" -lpthread -ldl -lm
done
"$WORK/forms"
python3 -I tools/random_check.py --table "$WORK/random.tsv"
RICEMATH_RANDOM_TABLE="$WORK/random.tsv" RICEMATH_RANDOM_REQUIRED=1 "$WORK/random"
