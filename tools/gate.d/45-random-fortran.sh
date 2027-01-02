# Fortran: the generated forms are current, and the random-input table agrees with fortran/.
set -eu
need() {
    command -v "$1" >/dev/null 2>&1 || { echo "MISSING TOOL: $1" >&2; exit 1; }
}
need python3
need gfortran
need fpm
python3 -I tools/gen_fortran.py --check
WORK=$(mktemp -d)
trap 'rm -f "$WORK/random.tsv"; rmdir "$WORK" 2>/dev/null || true' 0 HUP INT TERM
python3 -I tools/random_check.py --table "$WORK/random.tsv"
test -s "$WORK/random.tsv" || { echo "random check: table has no case" >&2; exit 1; }
LIB_DIR="$PWD/target/debug"
RICEMATH_RANDOM_TABLE="$WORK/random.tsv" RICEMATH_RANDOM_REQUIRED=1 \
    sh -c 'cd fortran && fpm test random_table --link-flag "-L$1 -Wl,-rpath,$1"' sh "$LIB_DIR"
