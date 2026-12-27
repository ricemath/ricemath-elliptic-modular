#!/usr/bin/env bash
# Usage: build_sdist.sh <OUT_FOLDER>
# Builds the Python source package with `maturin sdist` in python/. maturin takes LICENSE-MIT,
# LICENSE-APACHE and NOTICE from the root crate and stops when python/ holds copies of them
# ("already added"). So the copies are moved out before the build and put back on EXIT, also
# after a failure. Only the files that were moved out are put back.
set -euo pipefail
[ "$#" -eq 1 ] || { echo "usage: $0 <OUT_FOLDER>" >&2; exit 2; }
root=$(cd "$(dirname "$0")/../.." && pwd)
mkdir -p "$1"
out=$(cd "$1" && pwd)
parked=$(mktemp -d)
moved=()
restore() {
  local name
  for name in "${moved[@]+"${moved[@]}"}"; do
    mv -f "$parked/$name" "$root/python/$name"
  done
  rm -rf "$parked"
}
trap restore EXIT
for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [ -e "$root/python/$name" ]; then
    mv "$root/python/$name" "$parked/$name"
    moved+=("$name")
  fi
done
(cd "$root/python" && "${MATURIN:-maturin}" sdist --out "$out")
