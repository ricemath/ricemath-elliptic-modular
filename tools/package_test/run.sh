#!/usr/bin/env bash
# Test the crate package as a user gets it: unpack it outside the repository and run cargo test there
# with no python3, node or git on PATH. Runs from the repository root.
set -euo pipefail
repo=$PWD
fail() { echo "package test: $*" >&2; exit 1; }
for tool in cargo rustc rustdoc cc gcc ld as ar; do
  command -v "$tool" >/dev/null 2>&1 || fail "tool $tool not found"
done
work=$(mktemp -d "${TMPDIR:-/tmp}/package-test.XXXXXX")
trap 'python3 -I -c '\''import shutil, sys; shutil.rmtree(sys.argv[1])'\'' "$work"' EXIT
mkdir "$work/unpacked" "$work/bin"
# Until ricemath-core 0.1.3 is published, test a copy of the allowed shared dependency.
# The unpacked crate must not read dependency sources from the repository.
cp -R "$repo/vendor/generated/num-core" "$work/num-core"
patch_args=(--config "patch.crates-io.ricemath-core.path=\"$work/num-core\"")
nice -n 10 cargo package --no-verify --allow-dirty --offline \
  --target-dir "$work/build" \
  --config "patch.crates-io.ricemath-core.path=\"$repo/vendor/generated/num-core\""
crates=("$work"/build/package/ricemath-elliptic-modular-*.crate)
if [[ ${#crates[@]} -ne 1 || ! -f ${crates[0]} ]]; then fail "expected exactly one .crate file"; fi
python3 -I -c 'import sys, tarfile; tarfile.open(sys.argv[1]).extractall(sys.argv[2], filter="data")' \
  "${crates[0]}" "$work/unpacked"
for tool in cargo rustc rustdoc cc gcc ld as ar; do
  ln -s "$(command -v "$tool")" "$work/bin/$tool"
done
for tool in python3 node git; do
  printf '#!/bin/sh\necho "%s is not available in the package test" >&2\nexit 127\n' "$tool" >"$work/bin/$tool"
  chmod +x "$work/bin/$tool"
done
cargo_home=${CARGO_HOME:-$HOME/.cargo}
rustup_home=${RUSTUP_HOME:-$HOME/.rustup}
# The target folder is shared between runs and the tests bake in CARGO_MANIFEST_DIR: clean this crate first.
set +e
(
  renice 10 "$BASHPID" >/dev/null
  cd "$work"/unpacked/ricemath-elliptic-modular-* &&
  export RICEMATH_PACKAGE_TEST=1
  export PATH="$work/bin" CARGO_HOME="$cargo_home" RUSTUP_HOME="$rustup_home" \
    CARGO_TARGET_DIR="$repo/target/package-test" &&
  { cargo clean --offline -p ricemath-elliptic-modular "${patch_args[@]}" >/dev/null 2>&1 || true; } &&
  cargo test --offline --locked -j 2 --no-fail-fast "${patch_args[@]}" &&
  cargo test --offline --locked -j 2 --no-fail-fast --no-default-features "${patch_args[@]}"
) >"$work/out.txt" 2>&1
status=$?
set -e
if [[ $status -ne 0 ]]; then
  grep -E "^(test .* FAILED|failures:|---- |error)|panicked" "$work/out.txt" | head -80 >&2 || true
  tail -40 "$work/out.txt" >&2
  fail "cargo test failed in the unpacked package (exit $status)"
fi
total=0
while read -r n; do total=$((total + n)); done < <(sed -n 's/^test result: ok\. \([0-9][0-9]*\) passed.*/\1/p' "$work/out.txt")
echo "package test: $total tests passed in the unpacked package"
[[ $total -gt 0 ]] || fail "no test ran"
