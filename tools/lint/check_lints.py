"""Lint standard v1: tables, suppression baseline, and ruff pairs.

The repository root is two directories above ``tools/lint``. Run
``python3 -I tools/lint/check_lints.py`` from that root.
"""

from __future__ import annotations

import asyncio
import io
import json
import os
import re
import shutil
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SKIP_DIRS = {".git", "target", "node_modules", "__pycache__"}
REASON = 'reason = "'
NOQA_RE = re.compile(r"#\s*noqa\b")
ALLOW_RE = re.compile(r"(?<![\w:])allow\s*\(")
EXPECT_RE = re.compile(r"(?<![\w:])expect\s*\(")
MARKER_RE = re.compile(r"NOLINTNEXTLINE|NOLINT|cppcheck-suppress|//nolint:")
MARKER_SUFFIXES = {".c", ".h", ".cc", ".cpp", ".hpp", ".cxx", ".hh", ".rs", ".js", ".mjs"}

RUST_LINTS = [
    'rust_2018_idioms = { level = "deny", priority = -1 }',
    'missing_docs = "deny"',
    'missing_debug_implementations = "deny"',
    'unreachable_pub = "deny"',
    'trivial_casts = "deny"',
    'trivial_numeric_casts = "deny"',
    'unused_qualifications = "deny"',
    'unsafe_op_in_unsafe_fn = "deny"',
]
CLIPPY_LINTS = [
    'all = { level = "deny", priority = -1 }',
    'pedantic = { level = "deny", priority = -1 }',
    'many_single_char_names = "allow"',
    'allow_attributes = "deny"',
    'allow_attributes_without_reason = "deny"',
    'cognitive_complexity = "deny"',
    'dbg_macro = "deny"',
    'expect_used = "deny"',
    'float_cmp_const = "deny"',
    'indexing_slicing = "deny"',
    'lossy_float_literal = "deny"',
    'multiple_unsafe_ops_per_block = "deny"',
    'panic = "deny"',
    'print_stderr = "deny"',
    'print_stdout = "deny"',
    'std_instead_of_core = "deny"',
    'todo = "deny"',
    'undocumented_unsafe_blocks = "deny"',
    'unimplemented = "deny"',
    'unreachable = "deny"',
    'unwrap_used = "deny"',
]

TEXT_FILES = {
    ".cargo/config.toml": """\
[env]
CLIPPY_CONF_DIR = { value = "tools/lint", relative = true }
""",
    "tools/lint/clippy.toml": """\
cognitive-complexity-threshold = 20
too-many-lines-threshold = 80
too-many-arguments-threshold = 8
allow-unwrap-in-tests = true
allow-expect-in-tests = true
allow-panic-in-tests = true
allow-indexing-slicing-in-tests = true
allow-print-in-tests = true
""",
    "tools/lint/ruff.toml": """\
line-length = 100

[lint]
select = ["ALL"]
ignore = ["D203", "D213", "COM812", "ISC001", "N802", "N803", "N806", "PLR2004", "CPY001", \
"INP001", "S101", "T201"]
""",
    "tools/lint/clang-tidy.yaml": """\
Checks: '-*,bugprone-*,cert-*,clang-analyzer-*,performance-*,portability-*,readability-*,\
-bugprone-easily-swappable-parameters,-readability-identifier-length,\
-readability-magic-numbers,-readability-math-missing-parentheses,\
-readability-uppercase-literal-suffix,-cert-err33-c,\
-clang-analyzer-security.insecureAPI.DeprecatedOrUnsafeBufferHandling'
WarningsAsErrors: '*'
HeaderFilterRegex: 'capi/'
CheckOptions:
  readability-function-cognitive-complexity.Threshold: 20
  readability-function-size.LineThreshold: 80
""",
}
TSCONFIG = {
    "strict": True,
    "allowJs": True,
    "checkJs": True,
    "noEmit": True,
    "noUnusedLocals": True,
    "noUnusedParameters": True,
    "noImplicitReturns": True,
    "noFallthroughCasesInSwitch": True,
    "exactOptionalPropertyTypes": True,
    "noImplicitOverride": True,
    "target": "es2022",
    "lib": ["es2022", "dom"],
    "module": "nodenext",
    "moduleResolution": "nodenext",
    "types": [],
}


def rel(root: Path, path: Path) -> str:
    """Return the repository-relative path with forward slashes."""
    return path.relative_to(root).as_posix()


def walk(root: Path) -> list[Path]:
    """Return every file under root, skipping build and vcs directories."""
    found: list[Path] = []
    for dirpath, dirnames, filenames in os.walk(root):
        dirnames[:] = [name for name in dirnames if name not in SKIP_DIRS]
        found.extend(Path(dirpath) / name for name in filenames)
    return found


def read_text(path: Path) -> str:
    """Read UTF-8 text, or an empty string when the file is not text."""
    try:
        return path.read_text(encoding="utf-8")
    except (OSError, UnicodeError):
        return ""


def content_lines(text: str) -> list[str]:
    """Drop blank lines and full-line comments."""
    kept: list[str] = []
    for line in text.splitlines():
        stripped = line.strip()
        if not stripped or stripped.startswith("#"):
            continue
        kept.append(line.rstrip())
    return kept


def toml_sections(text: str) -> list[tuple[str, list[str]]]:
    """Split a TOML document into ``(header, content lines)`` pairs."""
    sections: list[tuple[str, list[str]]] = []
    header: str | None = None
    body: list[str] = []
    for line in text.splitlines():
        stripped = line.strip()
        is_header = stripped.startswith("[") and stripped.endswith("]")
        if is_header and not stripped.startswith("[["):
            if header is not None:
                sections.append((header, body))
            header = stripped
            body = []
        elif header is not None and stripped and not stripped.startswith("#"):
            body.append(stripped)
    if header is not None:
        sections.append((header, body))
    return sections


def section_body(sections: list[tuple[str, list[str]]], name: str) -> list[str] | None:
    """Return the body of the named table, when it exists."""
    for header, body in sections:
        if header == name:
            return body
    return None


def add(faults: list[tuple[str, str]], path: str, fault: str) -> None:
    """Record one fault."""
    faults.append((path, fault))


def check_workspace_lints(root: Path, faults: list[tuple[str, str]]) -> None:
    """R1: root lint tables, package ``[lints]``, and ``forbid(unsafe_code)``."""
    cargo_path = root / "Cargo.toml"
    text = read_text(cargo_path)
    sections = toml_sections(text)
    rust = section_body(sections, "[workspace.lints.rust]")
    clippy = section_body(sections, "[workspace.lints.clippy]")
    if rust != RUST_LINTS:
        add(faults, "Cargo.toml", "workspace.lints.rust is not the lint standard v1 table")
    if clippy != CLIPPY_LINTS:
        add(faults, "Cargo.toml", "workspace.lints.clippy is not the lint standard v1 table")
    lib = read_text(root / "src" / "lib.rs")
    if "#![forbid(unsafe_code)]" not in lib:
        add(faults, "src/lib.rs", "missing #![forbid(unsafe_code)]")
    manifests = [path for path in walk(root) if path.name == "Cargo.toml"]
    if not manifests:
        add(faults, "Cargo.toml", "no Cargo.toml in the repository")
    for path in manifests:
        check_package_lints(rel(root, path), read_text(path), faults)


def check_package_lints(path: str, text: str, faults: list[tuple[str, str]]) -> None:
    """Every package manifest uses the workspace lints and no local lint table."""
    sections = toml_sections(text)
    headers = [header for header, _body in sections]
    if "[package]" not in headers and path != "Cargo.toml":
        return
    for header in headers:
        if header.startswith("[lints."):
            add(faults, path, "has a [lints.*] table")
    body = section_body(sections, "[lints]")
    if body != ["workspace = true"]:
        add(faults, path, "missing [lints] workspace = true")


def check_config_files(root: Path, faults: list[tuple[str, str]]) -> None:
    """R2: lint config files match the standard, comments and blank lines aside."""
    for path, expected in TEXT_FILES.items():
        actual = read_text(root / path)
        if not actual:
            add(faults, path, "missing lint standard v1 text")
        elif content_lines(actual) != content_lines(expected):
            add(faults, path, "differs from the lint standard v1 text")
    ts_path = "tools/lint/tsconfig.lint.json"
    raw = read_text(root / ts_path)
    try:
        options = json.loads(raw).get("compilerOptions")
    except json.JSONDecodeError:
        options = None
    if options != TSCONFIG:
        add(faults, ts_path, "compilerOptions differ from the lint standard v1 text")


def skip_string(text: str, index: int) -> int:
    """Return the index just after a normal string that starts at ``index``."""
    index += 1
    while index < len(text):
        if text[index] == "\\":
            index += 2
            continue
        if text[index] == '"':
            return index + 1
        index += 1
    return index


def read_balanced(text: str, index: int, open_ch: str, close_ch: str) -> tuple[str, int]:
    """Read the span that starts just after an opening bracket."""
    depth = 1
    start = index
    while index < len(text):
        char = text[index]
        if char == '"':
            index = skip_string(text, index)
            continue
        if char == open_ch:
            depth += 1
        elif char == close_ch:
            depth -= 1
            if depth == 0:
                return text[start:index], index + 1
        index += 1
    return text[start:], len(text)


def rust_attributes(text: str) -> list[str]:
    """Return the inner text of each Rust attribute, skipping comments and strings."""
    found: list[str] = []
    index = 0
    limit = len(text)
    while index < limit:
        char = text[index]
        if char == "/" and index + 1 < limit and text[index + 1] == "/":
            newline = text.find("\n", index)
            index = limit if newline < 0 else newline + 1
            continue
        if char == "/" and index + 1 < limit and text[index + 1] == "*":
            end = text.find("*/", index + 2)
            index = limit if end < 0 else end + 2
            continue
        if char == '"':
            index = skip_string(text, index)
            continue
        if char == "'" and index + 2 < limit and text[index + 2] == "'" and text[index + 1] != "\\":
            index += 3
            continue
        if char != "#":
            index += 1
            continue
        cursor = index + 1
        if cursor < limit and text[cursor] == "!":
            cursor += 1
        while cursor < limit and text[cursor] in " \t\r\n":
            cursor += 1
        if cursor >= limit or text[cursor] != "[":
            index += 1
            continue
        inner, index = read_balanced(text, cursor + 1, "[", "]")
        found.append(inner)
    return found


def expect_names(inner: str) -> list[str]:
    """Return the lint names of each ``expect`` list in one attribute."""
    names: list[str] = []
    for match in EXPECT_RE.finditer(inner):
        args, _end = read_balanced(inner, match.end(), "(", ")")
        head = args.split("reason", 1)[0]
        for part in head.split(","):
            name = part.strip()
            if name:
                names.append(name)
    return names


def check_rust_attributes(text: str, name: str, faults: list[tuple[str, str]]) -> int:
    """Check Rust attribute reasons and return the exception count."""
    count = 0
    for inner in rust_attributes(text):
        if ALLOW_RE.search(inner):
            add(faults, name, "allow attribute")
        if EXPECT_RE.search(inner) and REASON not in inner:
            add(faults, name, "expect attribute has no reason")
        count += len(expect_names(inner))
    return count


def check_sources(root: Path, faults: list[tuple[str, str]]) -> dict[str, int]:
    """R3 and the per-file exception counts for R4."""
    counts: dict[str, int] = {}
    for path in walk(root):
        suffix = path.suffix
        if suffix not in MARKER_SUFFIXES and suffix != ".py":
            continue
        text = read_text(path)
        if not text and path.stat().st_size > 0:
            continue
        name = rel(root, path)
        count = 0
        if suffix == ".rs":
            count = check_rust_attributes(text, name, faults)
        if suffix == ".py" and NOQA_RE.search(text):
            add(faults, name, "a noqa directive is not allowed")
        if suffix in MARKER_SUFFIXES:
            count += len(MARKER_RE.findall(text))
        if count:
            counts[name] = count
    return counts


def check_baseline(root: Path, counts: dict[str, int], faults: list[tuple[str, str]]) -> int:
    """R4: ``baseline.txt`` equals the counted exceptions and states the shrink rule."""
    path = root / "tools" / "lint" / "baseline.txt"
    text = read_text(path)
    if "only shrinks" not in text:
        add(faults, "tools/lint/baseline.txt", "header must say that the baseline only shrinks")
    listed: dict[str, int] = {}
    for line in text.splitlines():
        stripped = line.strip()
        if not stripped or stripped.startswith("#"):
            continue
        parts = stripped.split()
        if len(parts) != 2 or not parts[1].isdigit():
            add(faults, "tools/lint/baseline.txt", f"bad baseline line {stripped}")
            continue
        listed[parts[0]] = int(parts[1])
    for name, count in sorted(counts.items()):
        if listed.get(name) != count:
            add(faults, name, f"exception count {count} differs from the baseline")
    for name, count in sorted(listed.items()):
        if counts.get(name) != count:
            add(faults, name, f"baseline count {count} differs from the file")
    return sum(listed.values())


def parse_ruff_codes(body: str) -> tuple[set[str], str | None]:
    """Parse the quoted codes in one baseline ignore list."""
    codes: set[str] = set()
    if body.strip():
        for part in body.strip().split(","):
            code = part.strip()
            if len(code) < 2 or code[0] != '"' or code[-1] != '"':
                return codes, f"bad code {code}"
            codes.add(code[1:-1])
    return codes, None


def parse_ruff_ignore(line: str, *, saw_table: bool) -> tuple[re.Match[str] | None, str | None]:
    """Check a baseline ignore line and return its path and code-list match."""
    if line.startswith("["):
        return None, f"unexpected table {line}"
    if not saw_table:
        return None, f"unexpected line {line}"
    match = re.fullmatch(r'"([^"]+)"\s*=\s*\[(.*)\]', line)
    if match is None:
        return None, f"unexpected ignore line {line}"
    return match, None


def parse_ruff_baseline(text: str) -> tuple[dict[str, set[str]] | None, str | None]:
    """Parse the ruff baseline, or return an error when it holds anything else."""
    saw_extend = False
    saw_table = False
    ignores: dict[str, set[str]] = {}
    for raw in text.splitlines():
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        if line == 'extend = "ruff.toml"':
            saw_extend = True
            continue
        if line == "[lint.extend-per-file-ignores]":
            saw_table = True
            continue
        match, error = parse_ruff_ignore(line, saw_table=saw_table)
        if match is None:
            return None, error
        codes, error = parse_ruff_codes(match.group(2))
        if error is not None:
            return None, error
        ignores[match.group(1)] = codes
    if not saw_extend:
        return None, 'missing extend = "ruff.toml"'
    if not saw_table:
        return None, "missing [lint.extend-per-file-ignores]"
    return ignores, None


def python_files(root: Path) -> list[str]:
    """Return sorted ``tools/`` and ``tests/`` Python paths."""
    found: list[str] = []
    for folder in ("tools", "tests"):
        base = root / folder
        if not base.is_dir():
            continue
        found.extend(rel(root, path) for path in walk(base) if path.suffix == ".py")
    return sorted(found)


async def run_ruff(root: Path, executable: str, files: list[str]) -> tuple[int, str, str]:
    """Run the resolved Ruff executable directly and capture its JSON output."""
    proc = await asyncio.create_subprocess_exec(
        executable,
        "check",
        "--config",
        "tools/lint/ruff.toml",
        "--output-format",
        "json",
        *files,
        cwd=root,
        stdout=asyncio.subprocess.PIPE,
        stderr=asyncio.subprocess.PIPE,
    )
    stdout, stderr = await proc.communicate()
    return (
        await proc.wait(),
        io.TextIOWrapper(io.BytesIO(stdout)).read(),
        io.TextIOWrapper(io.BytesIO(stderr)).read(),
    )


def ruff_pairs(root: Path, files: list[str]) -> tuple[set[tuple[str, str]] | None, str | None]:
    """Run ruff when it is installed. Return ``None`` for the set when it is absent."""
    ruff = shutil.which("ruff")
    if ruff is None or not files:
        return None, None
    returncode, stdout, stderr = asyncio.run(run_ruff(root, ruff, files))
    if returncode not in {0, 1}:
        detail = stderr.strip() or stdout.strip() or "ruff failed"
        return None, detail
    try:
        payload = json.loads(stdout or "[]")
    except json.JSONDecodeError:
        return None, "ruff json is not valid"
    pairs: set[tuple[str, str]] = set()
    for item in payload:
        filename = str(item.get("filename", ""))
        code = str(item.get("code", ""))
        path = Path(filename)
        if path.is_absolute():
            path = path.relative_to(root)
        pairs.add((path.as_posix(), code))
    return pairs, None


def check_ruff(root: Path, faults: list[tuple[str, str]]) -> None:
    """R5: the ruff baseline file holds only the ignore table, equal to ruff's pairs."""
    path = "tools/lint/ruff-baseline.toml"
    parsed, error = parse_ruff_baseline(read_text(root / path))
    if parsed is None:
        add(faults, path, error or "unreadable ruff baseline")
        return
    actual, ruff_error = ruff_pairs(root, python_files(root))
    if ruff_error is not None:
        add(faults, path, f"ruff check failed: {ruff_error}")
        return
    if actual is None:
        return
    expected = {(name, code) for name, codes in parsed.items() for code in codes}
    if actual != expected:
        missing = sorted(expected - actual)[:6]
        extra = sorted(actual - expected)[:6]
        add(faults, path, f"ruff pairs differ, baseline-only {missing}, ruff-only {extra}")


def check(root: Path) -> tuple[list[tuple[str, str]], int]:
    """Run every rule. Return the faults and the baseline total."""
    faults: list[tuple[str, str]] = []
    check_workspace_lints(root, faults)
    check_config_files(root, faults)
    counts = check_sources(root, faults)
    total = check_baseline(root, counts, faults)
    check_ruff(root, faults)
    return faults, total


def restore(path: Path, text: str) -> None:
    """Write ``text`` back after a self-test edit."""
    path.write_text(text, encoding="utf-8")


def self_test() -> int:
    """Copy the tree, require a pass, then require each bad edit to fail."""
    faults: list[tuple[str, str]] = []
    with tempfile.TemporaryDirectory() as tmp:
        dest = Path(tmp) / "repo"

        def skip(_directory: str, names: list[str]) -> set[str]:
            return {name for name in names if name in SKIP_DIRS}

        shutil.copytree(ROOT, dest, ignore=skip)
        clean, _total = check(dest)
        if clean:
            for path, fault in clean:
                add(faults, path, f"clean copy failed: {fault}")
        lib = dest / "src" / "lib.rs"
        lib_text = read_text(lib)
        restore(lib, lib_text + "\n#[allow(dead_code)]\n")
        if not check(dest)[0]:
            add(faults, "src/lib.rs", "allow(dead_code) was accepted")
        restore(lib, lib_text)
        cargo = dest / "Cargo.toml"
        cargo_text = read_text(cargo)
        old = 'pedantic = { level = "deny", priority = -1 }'
        if old not in cargo_text:
            add(faults, "Cargo.toml", "self-test could not find the pedantic line")
        else:
            restore(cargo, cargo_text.replace(old, 'pedantic = "warn"', 1))
            if not check(dest)[0]:
                add(faults, "Cargo.toml", "pedantic warn was accepted")
            restore(cargo, cargo_text)
        extra = '#[expect(clippy::unwrap_used, reason = "x")]\n'
        restore(lib, lib_text + "\n" + extra)
        if not check(dest)[0]:
            add(faults, "src/lib.rs", "unlisted expect was accepted")
    if faults:
        for path, fault in faults:
            print(f"check_lints: {path}: {fault}")
        return 1
    print("lint standard v1: self-test ok")
    return 0


def main() -> int:
    """Check the working tree, or run the self-test."""
    if "--self-test" in sys.argv:
        return self_test()
    faults, total = check(ROOT)
    if faults:
        for path, fault in faults:
            print(f"check_lints: {path}: {fault}")
        return 1
    print(f"lint standard v1: ok, {total} baseline exceptions")
    return 0


if __name__ == "__main__":
    sys.exit(main())
