# The Go package is checked against a new random table (RICEMATH_RANDOM_REQUIRED=1: no skip).
step "Go: random-input test against a new table"
need() {
    command -v "$1" >/dev/null 2>&1 || { echo "MISSING TOOL: $1" >&2; exit 1; }
}
need python3
need go
GO_RANDOM_WORK=$(mktemp -d)
python3 -I tools/random_check.py --table "$GO_RANDOM_WORK/random.tsv"
GO_RANDOM_STATUS=0
(cd go && RICEMATH_RANDOM_TABLE="$GO_RANDOM_WORK/random.tsv" RICEMATH_RANDOM_REQUIRED=1 \
    go test -count=1 -run TestRandomInputs -v ./) || GO_RANDOM_STATUS=$?
rm -f "$GO_RANDOM_WORK/random.tsv"
rmdir "$GO_RANDOM_WORK"
[ "$GO_RANDOM_STATUS" -eq 0 ] || exit "$GO_RANDOM_STATUS"
