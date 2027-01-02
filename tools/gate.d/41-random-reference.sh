# New random inputs are compared with independent mpmath references; a missing tool fails.
set -eu
need() {
    command -v "$1" >/dev/null 2>&1 || { echo "MISSING TOOL: $1" >&2; exit 1; }
}
need python3
python3 -I -c 'import mpmath' 2>/dev/null || { echo "MISSING TOOL: mpmath (version 1.3.0)" >&2; exit 1; }
python3 -I tools/random_check.py --reference --complete
