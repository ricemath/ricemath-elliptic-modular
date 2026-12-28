#!/usr/bin/env bash
# Gate of the Visual Basic package: build with no warning, run the tests and the page example.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
fail() { echo "FAIL: Visual Basic: $*" >&2; exit 1; }

cargo build --release --offline --locked -p ricemath-elliptic-modular-capi
lib="$PWD/target/release/libricemath_elliptic_modular_capi.so"
[[ -f "$lib" ]] || fail "the C library was not built"

# The replay tables are the files of tests/fixtures and tests/data that the C# step reads; no command writes them.
for f in tests/fixtures/values.tsv tests/fixtures/values_f32.tsv tests/data/uncertain_reference.tsv; do
  [[ -f "$f" ]] || fail "$f is missing"
done

out=target/vb
rm -rf "$out"
mkdir -p "$out/nosrc" "$out/example"
nosrc="$PWD/$out/nosrc"

# The example is the code block of the page, and its output is the text block that follows.
python3 -I - vb/README.md "$out/example" <<'PY'
import re
import sys
from pathlib import Path

text = Path(sys.argv[1]).read_text(encoding="utf-8")
start = text.index("## Quick start")
code = re.search(r"```vb\n(.*?)```", text[start:], re.S)
expect = re.search(r"```text\n(.*?)```", text[start:], re.S)
if not code or not expect:
    sys.exit("FAIL: Visual Basic: the page has no example or no output")
Path(sys.argv[2], "Program.vb").write_text(code.group(1), encoding="utf-8")
Path(sys.argv[2], "expected.txt").write_text(expect.group(1), encoding="utf-8")
PY

# vb/example/Program.vb is the code of the page, so the example that runs is the example that the page shows.
diff -u "$out/example/Program.vb" vb/example/Program.vb || fail "vb/example/Program.vb differs from the example of the page"

for project in vb/tests/RiceMath.EllipticModular.Vb.Tests.vbproj vb/example/Example.vbproj; do
  dotnet restore "$project" -p:RestoreSources="$nosrc" -p:RestoreIgnoreFailedSources=false
  dotnet build "$project" --no-restore -c Release -warnaserror
done

export RICEMATH_ELLIPTIC_MODULAR_LIB="$lib"
echo "== vb tests"
dotnet target/vb/bin/RiceMath.EllipticModular.Vb.Tests/Release/net10.0/RiceMath.EllipticModular.Vb.Tests.dll

echo "== vb page example"
dotnet target/vb/bin/Example/Release/net10.0/Example.dll > "$out/example/actual.txt"
diff -u "$out/example/expected.txt" "$out/example/actual.txt" || fail "the page example output differs"
echo "vb gate ok"
