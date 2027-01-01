# Random tables are scratch results for this gate run, never stored fixtures.
set -eu
need() {
    command -v "$1" >/dev/null 2>&1 || { echo "MISSING TOOL: $1" >&2; exit 1; }
}
need python3
WORK=$(mktemp -d)
trap 'rmdir "$WORK" 2>/dev/null || true' 0 HUP INT TERM
python3 -I tools/random_check.py --self-test
python3 -I tools/random_check.py --table "$WORK/random.tsv"
test -s "$WORK/random.tsv" || { echo "random check: table has no case" >&2; exit 1; }
# The checker refuses an empty table; also verify its output at the gate boundary.
python3 -I - "$WORK/random.tsv" <<'PY'
import pathlib
import sys

lines = pathlib.Path(sys.argv[1]).read_text().splitlines()
if not lines or not lines[0].startswith("# seed ") or not any(
    line and not line.startswith("#") and "\t" in line for line in lines[1:]
):
    sys.exit("random check: table has no case")
PY
