#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "$(dirname "$0")/.."
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$PATH"
export CARGO_NET_OFFLINE=true
# A missing program is an error in the gate, not a skipped test (see tests/tool_present/mod.rs).
export RICEMATH_REPO_TESTS=1
# The default cache is under $HOME, which a sandboxed gate run cannot always write.
export GOLANGCI_LINT_CACHE="${GOLANGCI_LINT_CACHE:-$PWD/target/golangci-lint-cache}"
J="-j 2"

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_ada_gprbuild() {
  command -v gprbuild >/dev/null 2>&1 || fail "required tool gprbuild is not installed; install gprbuild to build and test the Ada package"
}
require_tool() {
  command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"
}

if [[ "${1:-}" == "--check-ada-gprbuild" ]]; then
  require_ada_gprbuild
  exit 0
fi
require_target() {
  local installed target
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  while IFS= read -r target; do
    if [[ "$target" == "$1" ]]; then return; fi
  done <<< "$installed"
  fail "required Rust target $1 is not installed (rustup target add $1)"
}

# The gnatcheck tool is installed in a folder that is not on the default PATH.
if [ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]; then
  PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"
fi
# One check for all programs: it names every missing one at once and ends with exit code 1.
require_tools() {
  local tool missing=()
  for tool in "$@"; do
    command -v "$tool" >/dev/null 2>&1 || missing+=("$tool")
  done
  if [ "${#missing[@]}" -gt 0 ]; then
    for tool in "${missing[@]}"; do printf 'MISSING TOOL: %s\n' "$tool" >&2; done
    fail "required tool ${missing[0]} is not installed (${#missing[@]} missing: ${missing[*]})"
  fi
}
GATE_TOOLS=(c++ cargo cc clang-tidy cobc cppcheck dotnet eslint g++ gcc gfortran fpm gnat gnatcheck gnatformat gnatprove go gofumpt \
  goimports golangci-lint gprbuild gprls maturin mh_lint mh_metric mh_style mkoctfile nm node octave perl perlcritic perltidy \
  prettier prove pyright python3 R Rscript ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc)
if [[ "${1:-}" == "--check-tools" ]]; then
  shift
  require_tools "${@:-${GATE_TOOLS[@]}}"
  exit 0
fi
require_tools "${GATE_TOOLS[@]}"
require_target thumbv7em-none-eabihf
require_target wasm32-unknown-unknown
require_target x86_64-pc-windows-gnu
IFS= read -r cobc_first_line < <(cobc --version) || true
cobc_version=0
[[ "$cobc_first_line" =~ ([0-9]+)\.[0-9]+ ]] && cobc_version="${BASH_REMATCH[1]}"
[[ "$cobc_version" -ge 3 ]] || fail "cobc must be GnuCOBOL 3 or later"
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
python3 -c 'import pytest' >/dev/null 2>&1 || fail "required Python module pytest is missing"
Rscript -e 'library(testthat)' >/dev/null 2>&1 || fail "required R package testthat is missing"
for package in typescript typescript-eslint @types/node; do
  [[ -d "$JS_TOOLS/node_modules/$package" ]] || fail "required JavaScript package $package is missing"
done
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is missing"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is missing"

step() { printf '\n== %s\n' "$*"; }

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "checked copy of ricemath-core matches its SNAPSHOT (standard-library check)"
python3 -I tools/check_core_snapshot.py --self-test
python3 -I tools/check_core_snapshot.py

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "workflow actions are pinned by full commit hash"
node .github/workflows/gate-prerequisites.mjs --check-actions

step "workflow files name no retired macOS runner"
node .github/workflows/gate-prerequisites.mjs --check-runners

step "wheels workflow: py-v* publish job, trusted publishing, pinned actions"
node .github/workflows/gate-prerequisites.mjs --check-wheels

step "third-party notices: NOTICE carries the licence texts of the compiled crates"
python3 -I tools/third_party_notices.py --check

step "packages carry NOTICE with the licence files (npm, C archive, wheel source)"
python3 -I - <<'PYNOTICE'
import json
import pathlib
import re

def require(text, pattern, message):
    if not re.search(pattern, text):
        raise SystemExit(f"packages: {message}")

require(pathlib.Path("wasm/build-npm.sh").read_text(encoding="utf-8"), r"cp LICENSE-MIT LICENSE-APACHE NOTICE ", "wasm/build-npm.sh does not copy NOTICE")
files = json.loads(pathlib.Path("wasm/js/package.json").read_text(encoding="utf-8"))["files"]
if "NOTICE" not in files:
    raise SystemExit("packages: wasm/js/package.json files lacks NOTICE")
require(pathlib.Path(".github/workflows/c-release.yml").read_text(encoding="utf-8"), r'cp LICENSE-MIT LICENSE-APACHE NOTICE "\$package/"', "c-release.yml does not copy NOTICE")
require(pathlib.Path("tools/python/build_sdist.sh").read_text(encoding="utf-8"), r"for name in LICENSE-MIT LICENSE-APACHE NOTICE", "build_sdist.sh does not move NOTICE out of python/")
PYNOTICE

step "npm workflow: tag npm-v* publish from environment npm, dry run on manual run, pinned actions"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PYRELEASE'
import json
import pathlib
import re


def require(condition, message):
    if not condition:
        raise SystemExit(f"release files: {message}")


def scalar(value):
    value = value.strip()
    if len(value) >= 2 and value[0] == value[-1] and value[0] in "\"'":
        return value[1:-1]
    return value


citation = pathlib.Path("CITATION.cff").read_text(encoding="utf-8")
fields = dict(re.findall(r"^([\w-]+):[ \t]*(.*)$", citation, re.MULTILINE))
require(scalar(fields.get("cff-version", "")) == "1.2.0", "cff-version must be 1.2.0")
title = scalar(fields.get("title", ""))
require(bool(title), "CITATION.cff needs a title")
require(scalar(fields.get("license", "")) == "MIT OR Apache-2.0", "CITATION.cff license mismatch")
for field, value in re.findall(r"^\s*(?:-\s*)?(orcid|doi|date-released):[ \t]*(.*)$", citation, re.MULTILINE):
    require(value.strip() == '""', f"CITATION.cff owner field {field} must be absent or \"\"")

metadata = json.loads(pathlib.Path(".zenodo.json").read_text(encoding="utf-8"))
require(isinstance(metadata, dict), ".zenodo.json must be an object")
require(metadata.get("title") == title, "release titles differ")
require(metadata.get("license") == "MIT OR Apache-2.0", ".zenodo.json license mismatch")
for field in ("doi", "publication_date"):
    require(metadata.get(field) == "", f".zenodo.json owner field {field} must be empty")
creators = metadata.get("creators")
require(isinstance(creators, list) and bool(creators), ".zenodo.json needs creators")
for creator in creators:
    require(isinstance(creator, dict) and creator.get("orcid") == "", ".zenodo.json owner field orcid must be empty")
PYRELEASE

step "crates.io package: file list and size"
python3 -I - <<'PYPACKAGE'
import os
import pathlib
import subprocess
import tarfile
import tempfile

ALLOWED = ("Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
           "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff")
FOLDERS = ("src/", "tests/", "examples/", "benches/")
# Extra paths of the Cargo.toml include list that tests read; a name ending in / is a folder.
EXTRA = ("PLAN.md", "spec/", "docs/guide/")
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5000000


def fail(message):
    raise SystemExit(f"crates.io package: {message}")


def allowed(path):
    if path in ALLOWED or path.startswith(FOLDERS):
        return True
    return any(path == extra or (extra.endswith("/") and path.startswith(extra)) for extra in EXTRA)


result = subprocess.run(["cargo", "package", "--list", "--allow-dirty", "--offline"],
                        capture_output=True, text=True, check=False)
if result.returncode != 0:
    fail(f"cargo package --list failed with exit code {result.returncode}: {result.stderr.strip()}")
paths = [line.strip() for line in result.stdout.splitlines() if line.strip()]
for path in paths:
    if not allowed(path):
        fail(f"path not allowed in the package: {path}")
for path in REQUIRED:
    if path not in paths:
        fail(f"required path missing from the package: {path}")
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if pathlib.Path(path).is_file():
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > LIMIT:
    fail(f"archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: {len(paths)} files, archive {size} bytes")
PYPACKAGE

step "crates.io package: unpacked outside the repository, cargo test with no python3, node or git"
bash tools/package_test/run.sh

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py
python3 -I tools/bibliography.py --check

step "public functions have Usage, Examples, See also and Result Errors sections"
python3 -I tools/lint/check_fn_docs.py

step "user pages: function sections, plain words, footer, banned text (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "guide numbers-with-an-uncertainty: each example block and its output"
cargo test --offline --locked --test guide_uncertainty

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "pyo3 package python/pyo3: fmt, clippy -D warnings, build of pyrmathellipticmodular._native_pyo3"
PYO3_ARGS="--offline --locked $J --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3-build"
cargo fmt --manifest-path python/pyo3/Cargo.toml --check
PYO3_PYTHON=python3 cargo clippy $PYO3_ARGS --all-targets -- -D warnings
PYO3_PYTHON=python3 cargo build $PYO3_ARGS --release
mkdir -p target/pyo3
cp target/pyo3-build/release/lib_native_pyo3.so target/pyo3/_native_pyo3.abi3.so

step "pyo3 package: keep.rs lists every C function, free-threaded feature checks"
python3 -I tools/gen_keep.py --check
PYO3_PYTHON=python3 cargo check $PYO3_ARGS --no-default-features --features free-threaded

step "source package: contents, install with no built C library, replay test"
SDIST_DIR=$(mktemp -d)
trap 'rm -rf "$SDIST_DIR"' EXIT
cp LICENSE-MIT LICENSE-APACHE NOTICE python/
bash tools/python/build_sdist.sh "$SDIST_DIR" >/dev/null
for licence in LICENSE-MIT LICENSE-APACHE NOTICE; do
  [ -f "python/$licence" ] || fail "source package: build_sdist.sh did not put back python/$licence"
done
python3 -I - "$SDIST_DIR" <<'PYSDIST'
import pathlib
import sys
import tarfile

archives = sorted(pathlib.Path(sys.argv[1]).glob("*.tar.gz"))
if len(archives) != 1:
    raise SystemExit("source package: expected one .tar.gz")
with tarfile.open(archives[0]) as tar:
    names = [name.split("/", 1)[1] for name in tar.getnames() if "/" in name]
for licence in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    count = sum(1 for name in names if name == licence)
    if count != 1:
        raise SystemExit(f"source package: {licence} at the root {count} times, expected 1")
for banned in (".so", ".dylib", ".dll", ".a", ".lib", ".pyd"):
    found = [name for name in names if name.endswith(banned)]
    if found:
        raise SystemExit(f"source package: built file in the archive: {found}")
for prefix in ("src/", "capi/src/", "python/pyo3/src/"):
    if not any(name.startswith(prefix) and name.endswith(".rs") for name in names):
        raise SystemExit(f"source package: no Rust sources under {prefix}")
for required in ("Cargo.toml", "capi/Cargo.toml", "python/pyo3/Cargo.toml", "Cargo.lock",
                 "python/pyo3/Cargo.lock", "LICENSE-MIT", "LICENSE-APACHE"):
    if required not in names:
        raise SystemExit(f"source package: missing {required}")
PYSDIST
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-elliptic-modular-wasm --example fixture_results > target/python/fixture_results.tsv
bash tools/python/sdist_install_check.sh "$SDIST_DIR" target/python/fixture_results.tsv

step "source package workflow: no job runs maturin sdist directly; the sdist job calls build_sdist.sh"
python3 -I - <<'PYWORKFLOW'
import pathlib
import re

for path in sorted(pathlib.Path(".github/workflows").glob("*.yml")):
    if re.search(r"maturin\s+sdist", path.read_text(encoding="utf-8")):
        raise SystemExit(f"{path}: runs maturin sdist directly")
text = pathlib.Path(".github/workflows/wheels.yml").read_text(encoding="utf-8")
job = re.search(r"^  sdist:\n(.*?)(?=^  \S|\Z)", text, re.S | re.M)
if not job:
    raise SystemExit("wheels.yml: no sdist job")
if "tools/python/build_sdist.sh" not in job.group(1):
    raise SystemExit("wheels.yml: the sdist job does not call tools/python/build_sdist.sh")
if re.search(r"cp\s+LICENSE", job.group(1)):
    raise SystemExit("wheels.yml: the sdist job copies a licence file before the script")
PYWORKFLOW

# File guards allow checks for repository content that is not present yet.
step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
for f in $(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true); do node --check "$f"; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python: package name prefix is pyrmath"
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then
  fail "old Python name prefix: rename to pyrmath"
fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools .github/workflows -name '*.sh' | sort); do bash -n "$f"; done

step "library builds with the minimum Rust version (rust-version in Cargo.toml)"
msrv=$(sed -n 's/^rust-version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)
[[ -n "$msrv" ]] || fail "Cargo.toml has no rust-version"
toolchains=$(rustup toolchain list) || fail "cannot list Rust toolchains"
if printf '%s\n' "$toolchains" | awk '{print $1}' | grep -q "^${msrv}[.-]"; then
  RUSTUP_TOOLCHAIN="$msrv" CARGO_TARGET_DIR=target/msrv cargo check --offline --locked --release --workspace --lib
  printf 'msrv: cargo check ran with Rust %s\n' "$msrv"
elif [[ "${CI:-}" == "true" ]]; then
  fail "Rust toolchain $msrv is not installed (rustup toolchain install $msrv)"
else
  printf 'msrv: NOT RUN, Rust toolchain %s is not installed\n' "$msrv"
fi

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report equals docs/validation-report.json"
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp target/validation-report.json docs/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: header is generated"
python3 -I tools/gen_capi.py --check

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-elliptic-modular-capi
mkdir -p target/capi

step "C library: header names equal the exported symbols"
sed -n 's/^[a-z0-9_ *]*\(rm_elliptic_[a-z0-9_]*\)(.*/\1/p' capi/include/ricemath_elliptic.h capi/include/ricemath_elliptic_uncertain.h | sort > target/capi/header.names
nm -g --defined-only target/release/libricemath_elliptic_modular_capi.a 2>/dev/null | awk '$2 == "T" && $3 ~ /^rm_elliptic_/ {print $3}' | sort > target/capi/symbols.names
test -s target/capi/header.names
diff -u target/capi/header.names target/capi/symbols.names

step "C library: header is valid C99 and C++11"
printf '#include "ricemath_elliptic.h"\n' | cc -std=c99 -ffreestanding -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/include -x c -
printf '#include "ricemath_elliptic.h"\n' | c++ -std=c++11 -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/include -x c++ -
printf '#include "ricemath_elliptic_uncertain.h"\n' | cc -std=c99 -ffreestanding -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/include -x c -
printf '#include "ricemath_elliptic_uncertain.h"\n' | c++ -std=c++11 -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/include -x c++ -

step "C library: no_std static library (thumbv7em-none-eabihf)"
cargo rustc --offline --locked $J --release -p ricemath-elliptic-modular-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
test -s target/thumbv7em-none-eabihf/release/libricemath_elliptic_modular_capi.a

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_elliptic_modular_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke

step "C library: C99 test of the uncertain calls, reference replay and 4 threads"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/uncertain/calls.c target/release/libricemath_elliptic_modular_capi.a -ldl -lpthread -lm -o target/capi/uncertain_calls
target/capi/uncertain_calls tests/data/uncertain_reference.tsv

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_elliptic_modular_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_elliptic_modular_capi -lm -o target/capi/example-shared
awk '
  $0 == "<!-- expected output of capi/examples/example.c -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }
  marker { marker = 0 }
' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.actual
diff -u target/capi/example.expected target/capi/example.actual
LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.actual
diff -u target/capi/example.expected target/capi/example-shared.actual

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod || { echo 'Go module must use the standard library only'; exit 1; }
for f in MANIFEST reduce.tsv reduce_f32.tsv values.tsv values_f32.tsv; do
  cmp "tests/fixtures/$f" "go/testdata/fixtures/$f" || fail "go/testdata/fixtures/$f differs from tests/fixtures/$f"
done
(cd go && go build ./... && go vet ./...)

step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done

step "Go: staticcheck and golangci-lint"
(cd go && staticcheck -tags ricemath_capi ./...)
(cd go && golangci-lint run --build-tags ricemath_capi --allow-parallel-runners ./...)

step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)

step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)

step "Go: the module alone (a copy of go/ outside the repository)"
tmp=$(mktemp -d)
git archive --format=tar HEAD go | tar -xf - -C "$tmp"
(
  cd "$tmp/go"
  unset RICEMATH_REPO_TESTS
  export CGO_ENABLED=0
  test "$(go list -m)" = ricemath.com/elliptic-modular
  go build ./...
  go vet ./...
  go test -count=1 ./...
  go mod tidy -diff
)
rm -rf "$tmp"

step "Ada: no 'Epsilon attribute (use Model_Epsilon)"
# Real'Epsilon follows the declared digits of a type; Real'Model_Epsilon is the machine epsilon.
if hits=$(grep -rn "'Epsilon" ada/ --include='*.ads' --include='*.adb' --include='*.gpr' 2>/dev/null); [ -n "$hits" ]; then
  printf '%s\n' "$hits" >&2
  echo "FAILED: use Model_Epsilon instead of the 'Epsilon attribute (file:line above)" >&2
  exit 1
fi

step "Ada: build with warnings as errors (ada/)"
ADA_OBJ="$PWD/target/ada"
export ADA_OBJ
# The gnatcheck tool is installed in a folder that is not on the default PATH.
if [ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]; then
  PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"
  export PATH
fi
ada_have_build=0
require_ada_gprbuild
if command -v gprbuild >/dev/null 2>&1 && command -v gnat >/dev/null 2>&1; then
  ada_have_build=1
  gprbuild -q -p -j2 -P ada/ricemath_elliptic_modular.gpr
else
  fail "required tool gprbuild (with gnat) is not installed; install the package gprbuild and GNAT to build and test the Ada package"
fi

step "Ada: gnatformat --check"
if [ "$ada_have_build" = 1 ] && command -v gnatformat >/dev/null 2>&1; then
  gnatformat --check -U -P ada/ricemath_elliptic_modular.gpr
  gnatformat --no-project --check ada/tests/*.adb
else
  echo "SKIPPED: gnatformat"
fi

step "Ada: gnatcheck"
if [ "$ada_have_build" = 1 ] && command -v gnatcheck >/dev/null 2>&1; then
  mkdir -p target/ada
  # Remove an old findings file first, so that this run cannot print findings of an earlier run.
  gc_out="$ADA_OBJ/lib/gnatcheck.out"
  rm -f "$gc_out" "$ADA_OBJ/gnatcheck.out"
  gc_rc=0
  gc_gpr="$PWD/ada/ricemath_elliptic_modular.gpr"
  gc_rules="$PWD/ada/gnatcheck.rules"
  gc_msg="$(cd "$ADA_OBJ" && gnatcheck -q -P "$gc_gpr" -rules -from="$gc_rules" 2>&1)" || gc_rc=$?
  if [ "$gc_rc" -ne 0 ]; then
    # Print each finding (file:line:column and the rule text) from gnatcheck.out.
    gc_hits=""
    if [ -f "$gc_out" ]; then
      gc_hits="$(grep -E '^[^[:space:]:]+:[0-9]+:[0-9]+:' "$gc_out" || true)"
    fi
    if [ -n "$gc_hits" ]; then
      printf '%s\n' "$gc_hits" >&2
    else
      echo "gnatcheck failed (exit $gc_rc) and gave no finding with file:line:column." >&2
      echo "Looked for findings in: $gc_out" >&2
      echo "--- messages of gnatcheck ---" >&2
      printf '%s\n' "$gc_msg" | tr '\r' '\n' | grep -v '^ *Units remaining' >&2 || true
      if [ -f "$gc_out" ]; then
        echo "--- contents of $gc_out ---" >&2
        cat "$gc_out" >&2
      else
        echo "(the file does not exist)" >&2
      fi
    fi
    echo "FAILED: gnatcheck (exit $gc_rc)" >&2
    exit 1
  fi
else
  echo "SKIPPED: gnatcheck"
fi

step "Ada: gnatprove level 2, silver"
if [ "$ada_have_build" = 1 ] && command -v gnatprove >/dev/null 2>&1; then
  gnatprove -P ada/ricemath_elliptic_modular.gpr --level=2 --mode=silver --warnings=error
else
  echo "SKIPPED: gnatprove"
fi

step "Ada: AUnit tests (Float and Long_Float)"
if [ "$ada_have_build" = 1 ]; then
  if ! GPR_PROJECT_PATH="/usr/share/gpr${GPR_PROJECT_PATH:+:$GPR_PROJECT_PATH}" gprls -P ada/tests/tests.gpr >/dev/null 2>&1; then
    echo "FAILED: AUnit is missing or ada/tests/tests.gpr cannot be loaded (gprbuild is installed, so the Ada tests must run)" >&2
    GPR_PROJECT_PATH="/usr/share/gpr${GPR_PROJECT_PATH:+:$GPR_PROJECT_PATH}" gprls -P ada/tests/tests.gpr >&2 || true
    exit 1
  fi
  GPR_PROJECT_PATH="/usr/share/gpr${GPR_PROJECT_PATH:+:$GPR_PROJECT_PATH}" gprbuild -q -p -j2 -P ada/tests/tests.gpr
  "$ADA_OBJ/tests/test_runner"
else
  echo "SKIPPED: aunit"
fi

step "Perl: perl -c and podchecker (perl/)"
perl_files=()
while IFS= read -r -d '' f; do
  perl_files+=("$f")
  perl -Iperl/lib -c "$f"
done < <(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) -print0)
for f in "${perl_files[@]}"; do
  if [[ "$f" == *.pm ]]; then
    if out=$(podchecker -warnings -warnings "$f" 2>&1); then
      if [[ "$out" == *WARNING* || "$out" == *ERROR* ]]; then
        printf '%s\n' "$out"; exit 1
      fi
    else
      printf '%s\n' "$out"; exit 1
    fi
  fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
# Check the format of lint exceptions.
perl -ne '
  if (/\#\#\s*no\s+critic\b/x
      && !/\#\#\ no\ critic\ \([A-Za-z]\w*(?:::\w+)+\)\ --\ \S[^\r\n]*\s*$/x) {
    print "$ARGV:$.: lint exception needs a named policy and a reason\n";
    $bad = 1;
  }
  close ARGV if eof;
  END { exit($bad ? 1 : 0) }
' "${perl_files[@]}"
perlcritic --profile perl/.perlcriticrc "${perl_files[@]}"

step "Perl: perltidy -st shows no change"
for f in "${perl_files[@]}"; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done

step "Perl: tests under prove"
prove -I perl/lib -r perl/t

step "Perl: standalone CPAN tarball builds and passes make test outside the repository"
perl_build="$(mktemp -d)"
perl_unpack="$(mktemp -d)"
cp -R perl "$perl_build/perl"
(cd "$perl_build/perl" && perl Makefile.PL && make distcheck && make distmeta && make dist)
tar -xzf "$perl_build/perl/Math-RiceMath-EllipticModular-v0.1.2.tar.gz" -C "$perl_unpack"
(cd "$perl_unpack/Math-RiceMath-EllipticModular-v0.1.2" && perl Makefile.PL && make test)
rm -rf "$perl_build" "$perl_unpack"

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
cargo build --offline --locked $J --release -p ricemath-elliptic-modular-wasm --target wasm32-unknown-unknown
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_elliptic_modular_wasm.wasm target/wasm/elliptic-modular.wasm
node wasm/tests/check-types.mjs
cargo run --offline --locked $J --quiet -p ricemath-elliptic-modular-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/fixture_results.tsv
node wasm/tests/curve.mjs target/wasm/elliptic-modular.wasm
node wasm/tests/uncertain.mjs target/wasm/elliptic-modular.wasm tests/data/uncertain_reference.tsv
RICEMATH_ELLIPTIC_MODULAR_WASM="$PWD/target/wasm/elliptic-modular.wasm" node --test wasm/tests/readme.mjs

step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/elliptic-modular.wasm > target/wasm/example.actual
awk '
  $0 == "<!-- expected output of wasm/js/example.mjs -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }
  marker { marker = 0 }
' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
diff -u target/wasm/example.expected target/wasm/example.actual

step "Python: pyright --verifytypes reports 100 percent type completeness (python/)"
# Pyright is not in the tool list above: the setup provider table is outside this packet's scope.
# This explicit check stops the gate and says so when pyright is missing (the step is never skipped).
command -v pyright >/dev/null 2>&1 || fail "pyright is not installed: install pyright to run the type completeness step"
PYTHONPATH=python pyright --verifytypes pyrmathellipticmodular --ignoreexternal >target/pyright-verifytypes.txt 2>&1 || {
  cat target/pyright-verifytypes.txt >&2
  fail "pyright --verifytypes failed"
}
grep -q 'Type completeness score: 100%' target/pyright-verifytypes.txt || {
  cat target/pyright-verifytypes.txt >&2
  fail "pyright --verifytypes: completeness is below 100 percent"
}

step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml python
ruff format --config tools/lint/ruff.toml --check python
step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-elliptic-modular-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_ELLIPTIC_MODULAR_PYO3_DIR="$PWD/target/pyo3" RICEMATH_ELLIPTIC_MODULAR_LIB="$PWD/target/release/libricemath_elliptic_modular_capi.so" RICEMATH_ELLIPTIC_MODULAR_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests
step "Python: maturin wheel build (pyo3 module and ctypes layer), install in a fresh venv and replay"
ROOT_DIR=$PWD
bash tools/python/stage_licences.sh
rm -rf target/wheels target/wheel-venv target/wheel-run
command -v maturin >/dev/null 2>&1 || fail "required tool maturin is not installed (it builds the pyo3 wheel)"
(
  cd python
  CARGO_NET_OFFLINE=true CARGO_TARGET_DIR="$ROOT_DIR/target/pyo3-build" \
    maturin build --release --offline --locked --interpreter python3 --out "$ROOT_DIR/target/wheels" --quiet
)
WHEEL=$(python3 -I - <<'PYWHEEL'
import pathlib, sys, zipfile
wheels = sorted(pathlib.Path("target/wheels").glob("*.whl"))
names = [w.name for w in wheels]
if len(wheels) != 1 or not names[0].startswith("pyrmathellipticmodular-0.1.2-cp311-abi3-") or names[0].endswith("-any.whl"):
  sys.exit(f"expected exactly one pyrmathellipticmodular-0.1.2-cp311-abi3-<platform> wheel, found {names}")
members = zipfile.ZipFile(wheels[0]).namelist()
if not any(n.startswith("pyrmathellipticmodular/_native_pyo3.") and n.endswith((".so", ".pyd")) for n in members):
  sys.exit(f"{names[0]} has no compiled pyrmathellipticmodular/_native_pyo3 module: {members}")
missing = {f"pyrmathellipticmodular/{m}.py" for m in ("__init__", "_native", "_functions", "_errors")} - set(members)
if missing:
  sys.exit(f"{names[0]} lacks the ctypes layer files {sorted(missing)}")
for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
  copies = [m for m in members if m == name or m.endswith("/licenses/" + name) or m.endswith("/" + name) and ".dist-info/" in m]
  if not copies:
    sys.exit(f"{names[0]} has no {name}: {members}")
  if any(zipfile.ZipFile(wheels[0]).read(m) != pathlib.Path(name).read_bytes() for m in copies):
    sys.exit(f"{names[0]}: {name} differs from the root file")
print(wheels[0])
PYWHEEL
)
python3 -I tools/python/check_wheel_licences.py target/wheels
python3 -m venv --system-site-packages target/wheel-venv
target/wheel-venv/bin/python -m pip install --no-deps --no-index --quiet "$WHEEL"
mkdir -p target/wheel-run
(
  cd target/wheel-run
  unset PYTHONPATH RICEMATH_ELLIPTIC_MODULAR_PYO3_DIR
  VENV_PY="$ROOT_DIR/target/wheel-venv/bin/python"
  "$VENV_PY" -I -c 'import pathlib, sys, pyrmathellipticmodular as m; b = m._backend; p = pathlib.Path(b.__file__) if b else None; sys.exit(0 if b is not None and b.__name__ == "pyrmathellipticmodular._native_pyo3" and "wheel-venv" in str(p) and p.suffix in (".so", ".pyd") else f"the compiled module from the wheel is not in use: {b}")'
  # The C library is not in the wheel; the replay also runs the ctypes layer over the gate build.
  PYTHONDONTWRITEBYTECODE=1 RICEMATH_ELLIPTIC_MODULAR_REQUIRE_PYO3=wheel \
    RICEMATH_ELLIPTIC_MODULAR_LIB="$ROOT_DIR/target/release/libricemath_elliptic_modular_capi.so" \
    RICEMATH_ELLIPTIC_MODULAR_RESULTS="$ROOT_DIR/target/python/fixture_results.tsv" \
    "$VENV_PY" -m pytest -q -p no:cacheprovider "$ROOT_DIR/python/tests/test_replay.py"
)

step "Java: javac with all lint warnings and doclint as errors, and the tests over the C library"
require_tool javac
require_tool java
cargo build --offline --locked $J --release -p ricemath-elliptic-modular-capi
rm -rf target/java
mkdir -p target/java/classes target/java/test
find java/src/main -name "*.java" -print0 | xargs -0 javac -Xlint:all -Xdoclint:all/protected -Werror -d target/java/classes
find java/src/test -name '*.java' -print0 | xargs -0 javac -Xlint:all -Werror -cp target/java/classes -d target/java/test
for java_test in CoverageTest ReplayTest ErrorTest ThreadsTest UncertainTest CurveTest; do
  RICEMATH_ELLIPTIC_MODULAR_LIB="$PWD/target/release/libricemath_elliptic_modular_capi.so" \
    java --enable-native-access=ALL-UNNAMED -cp target/java/classes:target/java/test "com.ricemath.ellipticmodular.$java_test"
done

step "C#: dotnet build with no package source, dotnet format check, and the tests over the C library"
require_tool dotnet
cargo build --offline --locked $J --release -p ricemath-elliptic-modular-capi
for csharp_project in csharp/src/RiceMath.EllipticModular.csproj csharp/tests/RiceMath.EllipticModular.Tests.csproj; do
  dotnet restore "$csharp_project" --source "" -p:RestoreIgnoreFailedSources=true
  dotnet build "$csharp_project" --no-restore -c Release
  dotnet format "$csharp_project" --verify-no-changes --no-restore
done
RICEMATH_ELLIPTIC_MODULAR_LIB="$PWD/target/release/libricemath_elliptic_modular_capi.so" \
  dotnet target/csharp/bin/RiceMath.EllipticModular.Tests/Release/net10.0/RiceMath.EllipticModular.Tests.dll

step "C#: dotnet pack for this platform, the package checks, and the replay from the package alone"
bash csharp/pack.sh

step "Java jar: pom.xml, a jar for this platform made with the jar tool, and the replay from the jar alone"
python3 -I java/ci/check_pom.py java/pom.xml Cargo.toml .github/workflows/maven.yml
case "$(uname -m)" in aarch64 | arm64) jar_arch=aarch64 ;; *) jar_arch=x86_64 ;; esac
jar_dir="$PWD/target/java-jar"
rm -rf "$jar_dir"
mkdir -p "$jar_dir/res/native/linux-$jar_arch" "$jar_dir/test"
cp target/release/libricemath_elliptic_modular_capi.so "$jar_dir/res/native/linux-$jar_arch/"
jar --create --file "$jar_dir/ricemath-elliptic-modular.jar" -C target/java/classes . -C "$jar_dir/res" .
jar_listing="$jar_dir/jar-listing.txt"
jar tf "$jar_dir/ricemath-elliptic-modular.jar" > "$jar_listing"
grep -q "native/linux-$jar_arch/libricemath_elliptic_modular_capi.so" "$jar_listing"
find java/src/test -name '*.java' -print0 | xargs -0 javac -Xlint:all -Werror -cp "$jar_dir/ricemath-elliptic-modular.jar" -d "$jar_dir/test"
# ErrorTest runs above on the classes with no jar library: its failed load names the platform and the property.
env -u RICEMATH_ELLIPTIC_MODULAR_LIB -u LD_LIBRARY_PATH \
  java --enable-native-access=ALL-UNNAMED -cp "$jar_dir/ricemath-elliptic-modular.jar:$jar_dir/test" com.ricemath.ellipticmodular.ReplayTest

step "R package r/: C reference program, R CMD INSTALL of a copy, testthat"
r_build="$(mktemp -d)"
cargo build --offline --locked $J --release -p ricemath-elliptic-modular-capi
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include r/tests/c_reference.c target/release/libricemath_elliptic_modular_capi.a -ldl -lpthread -lm -o "$r_build/c_reference"
"$r_build/c_reference" > "$r_build/reference.txt"
mkdir "$r_build/lib"
cp -R r "$r_build/pkg"
RICEMATH_ELLIPTIC_ROOT="$PWD" R CMD INSTALL --library="$r_build/lib" "$r_build/pkg"
(cd "$r_build/pkg/tests" && R_LIBS="$r_build/lib" RICEMATH_ELLIPTIC_ROOT="$OLDPWD" RICEMATH_ELLIPTIC_C_REFERENCE="$r_build/reference.txt" Rscript testthat.R)
rm -rf "$r_build"

step "COBOL cobol/: GnuCOBOL replay of the reference rows over the C library"
cargo build --offline --locked $J --release -p ricemath-elliptic-modular-capi
cobol_build="$(mktemp -d)"
bash cobol/tests/run.sh "$PWD/target/release/libricemath_elliptic_modular_capi.a" "$cobol_build"
rm -rf "$cobol_build"

step "Ada: uncertain overloads replay the reference rows over the C library"
if [ "$ada_have_build" = 1 ]; then
  cargo build --offline --locked $J --release -p ricemath-elliptic-modular-capi
  ada_u_obj="$(mktemp -d)"
  (cd ada/tests && gprbuild -q -p -j2 -P uncertain.gpr -XADA_OBJ="$ada_u_obj" -XRM_CAPI_LIB="$OLDPWD/target/release/libricemath_elliptic_modular_capi.a")
  "$ada_u_obj/uncertain/uncertain_check" tests/data/uncertain_reference.tsv
else
  fail "required tool gprbuild is not installed; install the package gprbuild to run the Ada uncertain replay"
fi

step "Ada: docs/ada.md uncertain page builds with its command and prints its output"
if [ "$ada_have_build" = 1 ]; then
  ada_page="$(mktemp -d)"
  ada_root="$PWD"
  page_cmd='gnatmake -gnat2022 -Iada/src main.adb -largs target/release/libricemath_elliptic_modular_capi.a -ldl -lpthread -lm'
  if ! grep -qF -- "$page_cmd" docs/ada.md; then
    echo "FAILED: docs/ada.md has no build command of the uncertain section" >&2
    exit 1
  fi
  # The section "Numbers with an uncertainty" holds the program and its output block.
  ada_sec="$(awk '/^## Numbers with an uncertainty/{f=1;next} /^## /{f=0} f' docs/ada.md)"
  printf '%s\n' "$ada_sec" | awk '/^```ada$/{f=1;next} /^```$/{f=0} f' > "$ada_page/main.adb"
  printf '%s\n' "$ada_sec" | awk '/^```text$/{f=1;next} /^```$/{f=0} f' > "$ada_page/expected.txt"
  if ! cmp -s "$ada_page/main.adb" ada/examples/uncertain_example.adb; then
    echo "FAILED: the program of docs/ada.md differs from ada/examples/uncertain_example.adb" >&2
    exit 1
  fi
  cargo build --offline --locked $J --release -p ricemath-elliptic-modular-capi
  # The page command, run in the folder of main.adb; the include and library paths are absolute.
  (cd "$ada_page" && gnatmake -gnat2022 -I"$ada_root/ada/src" main.adb -largs "$ada_root/target/release/libricemath_elliptic_modular_capi.a" -ldl -lpthread -lm >/dev/null)
  "$ada_page/main" > "$ada_page/out.txt"
  diff "$ada_page/expected.txt" "$ada_page/out.txt"
  rm -rf "$ada_page"
else
  fail "required tool gprbuild is not installed; install the package gprbuild to build the Ada uncertain page"
fi

step "Fortran: C reference program, fpm build and test of a copy of fortran/"
f_build="$(mktemp -d)"
cargo build --offline --locked $J --release -p ricemath-elliptic-modular-capi
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include r/tests/c_reference.c target/release/libricemath_elliptic_modular_capi.a -ldl -lpthread -lm -o "$f_build/c_reference"
"$f_build/c_reference" > "$f_build/reference.txt"
cp -R fortran "$f_build/fortran"
(cd "$f_build/fortran" && RICEMATH_ELLIPTIC_CURVE_DATA="$OLDPWD/tests/data/curve.tsv" RICEMATH_ELLIPTIC_UNCERTAIN_REFERENCE="$OLDPWD/tests/data/uncertain_reference.tsv" RICEMATH_ELLIPTIC_C_REFERENCE="$f_build/reference.txt" fpm test --flag "-std=f2018 -Wall -Wextra -Werror" --link-flag "-Wl,--whole-archive $OLDPWD/target/release/libricemath_elliptic_modular_capi.a -Wl,--no-whole-archive -ldl -lpthread -lm")
rm -rf "$f_build"

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
python3 -I - <<'PYMATLAB'
import pathlib
import re
for path in pathlib.Path("matlab").rglob("*.m"):
    for line in path.read_text().splitlines():
        if "mh:ignore_style" in line and not re.search(r"mh:ignore_style -- \S", line):
            raise SystemExit(f"{path}: missing style justification")
        if "pragma Justify" in line and not re.search(r'Justify\([^,]+, "[^"]+", "[^"\s][^"]*"\)', line):
            raise SystemExit(f"{path}: missing metric justification")
PYMATLAB
mh_style matlab/
mh_lint matlab/
mh_metric --ci matlab/
step "MATLAB: MEX gateway C lint"
M_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
M_SYS=$(mkoctfile -p OCTINCLUDEDIR)
M_WARN="-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer"
gcc -std=c99 $M_WARN $M_INC -isystem "$M_SYS" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_INC -isystem "$M_SYS"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $M_INC --include="$M_SYS/mex.h" matlab/src/mex_core.c
step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-elliptic-modular-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_elliptic_modular_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_ellipticmodular_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-elliptic-modular-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_ELLIPTIC_MODULAR_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"

step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs functions-json --check
else
  echo "SKIPPED: no Excel add-in tooling; functions.json check"
fi
step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
tsc --noEmit --strict --erasableSyntaxOnly --allowImportingTsExtensions --module nodenext --moduleResolution nodenext --target es2022 --skipLibCheck --noUncheckedIndexedAccess --verbatimModuleSyntax --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/dispatch.test.ts
step "Excel: eslint (typescript-eslint strict) and prettier --check"
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel
if grep -rnE 'eslint-disable' excel --include='*.ts' --include='*.mjs' | grep -vE 'eslint-disable-next-line [@a-z/-]+ -- \S'; then
  echo "eslint-disable needs a rule and ' -- <reason>'"; exit 1
fi
step "Excel: manifest check"
if [ -f excel/manifest.xml ] && [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs check-manifest
else
  echo "SKIPPED: no Excel manifest or add-in tooling; manifest check"
fi
step "Excel: custom functions under Node over the wasm module"
RICEMATH_ELLIPTIC_MODULAR_WASM="$PWD/target/wasm/elliptic-modular.wasm" RICEMATH_ELLIPTIC_MODULAR_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs build target/excel/dist
else
  echo "SKIPPED: no Excel add-in tooling; add-in build"
fi

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
mkdir -p target/xll
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-elliptic-modular-capi
step "XLL: cross build with -Werror"
XLL_NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-elliptic-modular-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1)
NATIVE=$(printf '%s\n' "$XLL_NATIVE" | sed -n 's/.*native-static-libs: //p')
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
XLL_LIB="target/$XLL_TARGET/release/libricemath_elliptic_modular_capi.a"
$XLL_CC $XLL_FLAGS -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -static-libgcc -o target/xll/ricemath_ellipticmodular.xll
$XLL_CC $XLL_FLAGS -Wl,--export-all-symbols excel-xll/tests/harness.c excel-xll/tests/docs.c excel-xll/tests/replay.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
step "XLL: clang-tidy and cppcheck"
XLL_SYSTEM=$($XLL_CC -print-sysroot)
XLL_SYSTEM=${XLL_SYSTEM:-/usr/x86_64-w64-mingw32}
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/docs.c excel-xll/tests/replay.c -- --target=x86_64-w64-mingw32 -std=c11 -Icapi/include -Iexcel-xll/src -isystem "$XLL_SYSTEM/include"
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/docs.c excel-xll/tests/replay.c
step "XLL: UDF harness under wine"
cargo run --offline --locked $J --quiet -p ricemath-elliptic-modular-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_ellipticmodular.xll target/xll/fixture_results.tsv tests/fixtures

step "user text: no plan row, no task name in pages, citations or doc comments (standard-library check)"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi

step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi

step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi

step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
printf '\nGATE GREEN\n'
