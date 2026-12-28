#!/usr/bin/env bash
# Gate of the Kotlin package: generator check, Java and Kotlin compile, tests, and the page example.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
fail() { echo "FAIL: Kotlin: $*" >&2; exit 1; }
command -v javac >/dev/null 2>&1 || fail "javac is not installed"
command -v java >/dev/null 2>&1 || fail "java is not installed"
kotlinc_real="$(readlink -f "$(command -v kotlinc)")"
stdlib="$(dirname "$kotlinc_real")/../lib/kotlin-stdlib.jar"
[[ -f "$stdlib" ]] || fail "kotlin-stdlib.jar is not in $(dirname "$kotlinc_real")/../lib"
stdlib="$(readlink -f "$stdlib")"

python3 -I tools/gen_kotlin.py --check

cargo build --release --offline --locked -p ricemath-elliptic-modular-capi
lib="$PWD/target/release/libricemath_elliptic_modular_capi.so"
[[ -f "$lib" ]] || fail "the C library was not built"

# The replay tables are the files of tests/fixtures that the Java step reads; no command writes them.
for f in values.tsv values_f32.tsv reduce.tsv reduce_f32.tsv; do
  [[ -f "tests/fixtures/$f" ]] || fail "tests/fixtures/$f is missing"
done

out=target/kotlin
rm -rf "$out"
mkdir -p "$out/java" "$out/classes" "$out/example"
find java/src/main -name '*.java' -print0 | xargs -0 javac --release 22 -d "$out/java"
find kotlin/src/main kotlin/src/test -name '*.kt' -print0 \
  | xargs -0 kotlinc -Werror -jvm-target 22 -cp "$out/java" -d "$out/classes"

run() {
  java --enable-native-access=ALL-UNNAMED \
    -Dricemath.elliptic-modular.lib="$lib" \
    -cp "$out/java:$out/classes:$stdlib" "$@"
}
for t in coverage replay errors page; do
  echo "== kotlin test: $t"
  run TestMainKt "$t"
done

echo "== kotlin page example"
python3 -I - kotlin/README.md "$out/example" <<'PY'
import re
import sys
from pathlib import Path

text = Path(sys.argv[1]).read_text(encoding="utf-8")
start = text.index("## Quick start")
code = re.search(r"```kotlin\n(.*?)```", text[start:], re.S)
expect = re.search(r"```text\n(.*?)```", text[start:], re.S)
if not code or not expect:
    sys.exit("FAIL: Kotlin: the page has no example or no output")
Path(sys.argv[2], "Example.kt").write_text(code.group(1), encoding="utf-8")
Path(sys.argv[2], "expected.txt").write_text(expect.group(1), encoding="utf-8")
PY
kotlinc -Werror -jvm-target 22 -cp "$out/java:$out/classes" -d "$out/example/classes" "$out/example/Example.kt"
java --enable-native-access=ALL-UNNAMED \
  -Dricemath.elliptic-modular.lib="$lib" \
  -cp "$out/java:$out/classes:$out/example/classes:$stdlib" ExampleKt > "$out/example/actual.txt"
diff "$out/example/expected.txt" "$out/example/actual.txt" || fail "the output of the page example differs"
echo "Kotlin gate ok"
