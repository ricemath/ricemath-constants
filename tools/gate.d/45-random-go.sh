step "Go: random-input test against a new table"
need() {
    command -v "$1" >/dev/null 2>&1 || { echo "MISSING TOOL: $1" >&2; exit 1; }
}
need python3
need go
RANDOM_GO_WORK=$(mktemp -d)
trap 'rm -rf "$RANDOM_GO_WORK"' 0 HUP INT TERM
python3 -I tools/random_check.py --table "$RANDOM_GO_WORK/random.tsv"
RICEMATH_RANDOM_TABLE="$RANDOM_GO_WORK/random.tsv" RICEMATH_RANDOM_REQUIRED=1 \
    sh -c 'cd go && go test -count=1 -run TestRandomInputs -v ./ | tail -5'
