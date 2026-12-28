#!/usr/bin/env bash
# Gate of the Swift package: generator check, C library, build with warnings as errors, tests,
# and the example of the page (built as a user would build it, with a path dependency).
set -euo pipefail
cd "$(dirname "$0")/.."

command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }
fail() { echo "FAIL: Swift: $*" >&2; exit 1; }

python3 -I tools/gen_swift.py --check

cargo build --release --offline --locked -p ricemath-elliptic-modular-capi
libdir="$PWD/target/release"
[[ -f "$libdir/libricemath_elliptic_modular_capi.so" ]] || fail "the C library was not built"

# The replay tables are the files of tests/fixtures that the Java step reads; no command writes them.
for f in values.tsv values_f32.tsv reduce.tsv reduce_f32.tsv; do
  [[ -f "tests/fixtures/$f" ]] || fail "tests/fixtures/$f is missing"
done

out="$PWD/target/swift"
mkdir -p "$out"
flags=(-Xswiftc -warnings-as-errors -Xlinker "-L$libdir" -Xlinker -rpath -Xlinker "$libdir")

echo "== swift test"
swift test --package-path swift --scratch-path "$out" "${flags[@]}" 2>&1 | tee "$out/test.log"
grep -qiE "skipped" "$out/test.log" && fail "a test was skipped"
count="$(grep -oE 'Executed [0-9]+ tests?' "$out/test.log" | awk '{print $2}' | sort -n | tail -1)"
[[ -n "$count" && "$count" -gt 0 ]] || fail "no XCTest test was executed"
grep -qE "with [1-9][0-9]* failures?" "$out/test.log" && fail "a test failed"
echo "Swift tests executed: $count"

echo "== swift page example"
page="$PWD/target/swift-page"
rm -rf "$page"
mkdir -p "$page/Sources/PageExample"
python3 -I - swift/README.md "$page" <<'PY'
import re
import sys
from pathlib import Path

text = Path(sys.argv[1]).read_text(encoding="utf-8")
start = text.index("## Quick start")
code = re.search(r"```swift\n(.*?)```", text[start:], re.S)
expect = re.search(r"```text\n(.*?)```", text[start:], re.S)
if not code or not expect:
    sys.exit("FAIL: Swift: the page has no example or no output")
root = Path(sys.argv[2])
(root / "Sources/PageExample/main.swift").write_text(code.group(1), encoding="utf-8")
(root / "expected.txt").write_text(expect.group(1), encoding="utf-8")
PY
cat > "$page/Package.swift" <<PKG
// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "PageExample",
    dependencies: [.package(path: "$PWD/swift")],
    targets: [
        .executableTarget(
            name: "PageExample",
            dependencies: [.product(name: "RiceMathEllipticModular", package: "swift")]),
    ],
    swiftLanguageModes: [.v6]
)
PKG
swift build --package-path "$page" --scratch-path "$page/.build" "${flags[@]}"
"$page/.build/debug/PageExample" > "$page/actual.txt"
diff "$page/expected.txt" "$page/actual.txt" || fail "the output of the page example differs"
diff "$page/Sources/PageExample/main.swift" swift/Sources/RiceMathEllipticModularExample/main.swift \
  || fail "the example program of the package differs from the page"
swift build --package-path swift --scratch-path "$out" --product RiceMathEllipticModularExample "${flags[@]}"
"$out/debug/RiceMathEllipticModularExample" > "$page/package-actual.txt"
diff "$page/expected.txt" "$page/package-actual.txt" || fail "the output of the example program differs"
echo "Swift gate ok"
