#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }

fail() { echo "PHP gate: $*" >&2; exit 1; }

php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || fail "PHP is older than 8.2: $(php -r 'echo PHP_VERSION;')"
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || fail "the PHP extension ffi is not loaded"

python3 -I tools/gen_php.py --check

cargo build --release --offline --locked -p ricemath-elliptic-modular-capi
lib="$PWD/target/release/libricemath_elliptic_modular_capi.so"
[[ -f "$lib" ]] || fail "the C library was not built: $lib"

# The replay data is in tests/fixtures; the Java step of tools/gate.sh reads the same files.
mkdir -p target/php
while IFS= read -r -d '' file; do
  php -l "$file" >/dev/null
done < <(find php -name '*.php' -print0)

for test in coverage errors loader replay page; do
  RICEMATH_ELLIPTIC_MODULAR_LIB="$lib" php -d ffi.enable=1 -d error_reporting=-1 -d display_errors=1 "php/tests/${test}_test.php"
done
echo "PHP gate ok"
