#!/usr/bin/env bash
# Usage: sdist_install_check.sh <folder with the .tar.gz> <results file>
# Installs the source package into a new virtual environment with no built C library, then runs the
# replay test on it. Fails when the install has a _lib/ folder or the ctypes layer does not load
# the file of the pyo3 module.
set -euo pipefail
[ "$#" -eq 2 ] || { echo "usage: $0 <folder with the .tar.gz> <results file>" >&2; exit 2; }
folder=$(cd "$1" && pwd)
results=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
root=$(cd "$(dirname "$0")/../.." && pwd)
shopt -s nullglob
archives=("$folder"/*.tar.gz)
[ "${#archives[@]}" -eq 1 ] || { echo "expected one .tar.gz in $folder" >&2; exit 1; }
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
unset RICEMATH_ELLIPTIC_MODULAR_LIB PYTHONPATH
python3 -m venv --system-site-packages "$work/venv"
py="$work/venv/bin/python"
[ -x "$py" ] || py="$work/venv/Scripts/python"
if "$py" -c 'import maturin' >/dev/null 2>&1; then
  "$py" -m pip install --no-deps --no-build-isolation --quiet "${archives[0]}"
else
  # maturin is a program, not a Python module: build the wheel from the unpacked archive.
  mkdir "$work/src" "$work/wheels"
  tar -xzf "${archives[0]}" -C "$work/src"
  (cd "$work"/src/*/ && maturin build --release --offline -i "$py" --out "$work/wheels")
  "$py" -m pip install --no-deps --no-index --quiet "$work"/wheels/*.whl
fi
site=$("$py" -c 'import os, pyrmathellipticmodular as m; print(os.path.dirname(m.__file__))')
if [ -e "$site/_lib" ]; then echo "the install has a _lib/ folder: $site/_lib" >&2; exit 1; fi
mkdir "$work/run" && cd "$work/run"
"$py" -I -c '
import importlib.util
from pyrmathellipticmodular import _native
origin = importlib.util.find_spec("pyrmathellipticmodular._native_pyo3").origin
assert _native.LIB._name == origin, f"ctypes loaded {_native.LIB._name}, not {origin}"
'
RICEMATH_ELLIPTIC_MODULAR_RESULTS="$results" "$py" -m pytest -q -p no:cacheprovider "$root/python/tests/test_replay.py"
