#!/usr/bin/env bash
# Copy release licence files from the repository root into python/ before wheel builds.
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [ ! -f "$root/$name" ]; then
    echo "missing repository licence file: $root/$name" >&2
    exit 1
  fi
done
cp "$root/LICENSE-MIT" "$root/LICENSE-APACHE" "$root/NOTICE" "$root/python/"
