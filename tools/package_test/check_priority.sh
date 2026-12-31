#!/usr/bin/env bash
# Exercise the package runner with an inherited low priority and a small synthetic archive.
set -euo pipefail
work=$(mktemp -d "${TMPDIR:-/tmp}/package-priority.XXXXXX")
trap 'python3 -I -c '\''import shutil, sys; shutil.rmtree(sys.argv[1])'\'' "$work"' EXIT
mkdir -p "$work/repo/tools/package_test" "$work/repo/vendor/generated/num-core" "$work/bin"
cp tools/package_test/run.sh tools/package_test/report.awk "$work/repo/tools/package_test/"
python3 -I - "$work/archive.crate" <<'PY'
import io
import sys
import tarfile

with tarfile.open(sys.argv[1], "w:gz") as archive:
    content = b"# synthetic package for the runner regression test\n"
    entry = tarfile.TarInfo("ricemath-elliptic-modular-0.0.0/Cargo.toml")
    entry.size = len(content)
    archive.addfile(entry, io.BytesIO(content))
PY
cat > "$work/bin/cargo" <<'SH'
#!/bin/bash
set -euo pipefail
if [[ "$1" == package ]]; then
  while [[ "$1" != --target-dir ]]; do shift; done
  mkdir -p "$2/package"
  cp "$PACKAGE_PRIORITY_ARCHIVE" "$2/package/ricemath-elliptic-modular-0.0.0.crate"
else
  [[ "$1" == test && "$RICEMATH_PACKAGE_TEST" == 1 ]]
  [[ "$PWD" == */unpacked/ricemath-elliptic-modular-0.0.0 ]]
  echo 'test result: ok. 1 passed; 0 failed;'
  if [[ " $* " == *' --no-default-features '* ]]; then
    exit "${PACKAGE_PRIORITY_EXIT:-0}"
  fi
fi
SH
# No process may request a higher scheduling priority, even where it has permission to do so.
printf '#!/bin/bash\necho "unexpected renice call" >&2\nexit 1\n' > "$work/bin/renice"
chmod +x "$work/bin/cargo" "$work/bin/renice"
export PACKAGE_PRIORITY_ARCHIVE="$work/archive.crate"
export PATH="$work/bin:$PATH"
cd "$work/repo"
nice -n 15 bash tools/package_test/run.sh
# A late cargo failure must remain a failure even after a successful test summary.
if PACKAGE_PRIORITY_EXIT=17 nice -n 15 bash tools/package_test/run.sh; then
  echo 'package priority: failed cargo invocation was accepted' >&2
  exit 1
fi
printf 'package priority: inherited priority and cargo failure propagation passed\n'
