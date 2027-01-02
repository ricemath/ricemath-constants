#!/usr/bin/env bash
# Fetch what the offline gate needs from the repository. The tools come from the shared gate image.
set -euo pipefail
cd "$(dirname "$0")/../.."
for lock in $(git ls-files '*Cargo.lock'); do
  folder=$(dirname "$lock")
  cargo fetch --locked --manifest-path "$folder/Cargo.toml"
done
# The reference mode of tools/random_check.py needs mpmath at this version.
python3 -c 'import mpmath; assert mpmath.__version__ == "1.3.0"' 2>/dev/null \
  || python3 -m pip install --user 'mpmath==1.3.0'
