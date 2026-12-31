# Exact numbers: integer fractions, one rounding; cited: source for measured values,
# exact-ok: reason for limits; cited-begin/end and exact-ok-begin/end for tables.
"""Reject unmarked, non-dyadic Rust decimal literals in the declared scope."""

from __future__ import annotations

import argparse
import re
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
NUMBER = re.compile(
    r"(?<![\w])(?:0[xX][\da-fA-F_]+|0[oO][0-7_]+|0[bB][01_]+|"
    r"\d[\d_]*(?:\.(?![.a-zA-Z_])\d[\d_]*|\.(?![.\w]))?"
    r"(?:[eE][+-]?\d[\d_]*)?)(?:[a-zA-Z]\w*)?"
)
QUOTED = re.compile(
    r'r(?P<hashes>\#*)".*?"(?P=hashes)|"(?:\\.|[^"\\])*"|'
    r"'(?:\\(?:u\{[\da-fA-F_]+\}|x[\da-fA-F]{2}|.)|[^'\\\n])'",
    re.DOTALL,
)
MARK = re.compile(r"^(cited|exact-ok)(-begin)?:\s*(.*)$")


def block_end(text: str, start: int) -> int:
    """Find the end of a possibly nested Rust block comment."""
    depth = 1
    pos = start + 2
    while pos < len(text) and depth:
        if text.startswith("/*", pos):
            depth += 1
            pos += 2
        elif text.startswith("*/", pos):
            depth -= 1
            pos += 2
        else:
            pos += 1
    return pos


def ignored_end(text: str, pos: int) -> int:
    """Find a comment or quoted token beginning at pos, or leave pos unchanged."""
    if text.startswith("/*", pos):
        return block_end(text, pos)
    if text.startswith("//", pos):
        end = text.find("\n", pos)
        return len(text) if end == -1 else end
    quoted = QUOTED.match(text, pos)
    return quoted.end() if quoted else pos


def code_and_comments(text: str) -> tuple[str, dict[int, str]]:
    """Blank non-code tokens, preserving offsets and actual line comments."""
    code = list(text)
    comments: dict[int, str] = {}
    pos = 0
    line = 1
    while pos < len(text):
        end = ignored_end(text, pos)
        if end == pos:
            line += text[pos] == "\n"
            pos += 1
            continue
        if text.startswith("//", pos):
            comments[line] = text[pos + 2 : end].strip()
        for index in range(pos, end):
            if text[index] == "\n":
                line += 1
            else:
                code[index] = " "
        pos = end
    return "".join(code), comments


def marked_lines(code: str, comments: dict[int, str], path: str) -> tuple[set[int], list[str]]:
    """Validate mark reasons and collect the exempt production line numbers."""
    active: set[str] = set()
    marked: set[int] = set()
    errors: list[str] = []
    for line, source in enumerate(code.splitlines(), 1):
        if source.strip() == "#[cfg(test)]":
            break
        comment = comments.get(line, "")
        if comment in {"cited-end", "exact-ok-end"}:
            active.discard(comment.removesuffix("-end"))
        match = MARK.fullmatch(comment)
        if match:
            kind, begin, reason = match.groups()
            if not reason.strip():
                errors.append(f"{path}:{line}: {kind}{begin or ''}: mark needs text")
            elif begin:
                active.add(kind)
            else:
                marked.add(line)
        if active:
            marked.add(line)
    return marked, errors


def decimal_value(literal: str) -> Fraction | None:
    """Return an exact decimal value, or None for an integer or radix token."""
    if literal.lower().startswith(("0x", "0o", "0b")):
        return None
    value = literal.replace("_", "")
    is_float = value.endswith(("f32", "f64"))
    if is_float:
        value = value[:-3]
    elif re.search(r"[a-df-zA-DF-Z]", value):
        return None
    if not is_float and not any(char in value for char in ".eE"):
        return None
    return Fraction(value)


def literal_errors(source: str, path: str, line: int) -> list[str]:
    """Report non-dyadic decimals while ignoring tuple field indices."""
    errors: list[str] = []
    for match in NUMBER.finditer(source):
        prefix = source[: match.start()].rstrip()
        if prefix.endswith(".") and not prefix.endswith(".."):
            continue
        literal = match.group()
        value = decimal_value(literal)
        if value is not None and value.denominator & (value.denominator - 1):
            errors.append(f"{path}:{line}: literal {literal} is not exact; use a fraction or mark")
    return errors


def check_text(text: str, path: str) -> list[str]:
    """Return diagnostics for the production Rust code in text."""
    code, comments = code_and_comments(text)
    marked, errors = marked_lines(code, comments, path)
    for line, source in enumerate(code.splitlines(), 1):
        if source.strip() == "#[cfg(test)]":
            break
        if line not in marked:
            errors.extend(literal_errors(source, path, line))
    return errors


def passing_cases() -> tuple[str, ...]:
    """Supply every required passing lexical and annotation form."""
    return (
        "1.0 / 3.0",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7; 0xFF; 0b1; 0o7; 1_000",
        "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
        '"0.1"; // 0.1\n/* 0.1 /* 0.1 */ 0.1 */ r#"0.3"#',
        "3f64 + 2_f32 + 1_000.5",
        "#[cfg(test)]\n0.3",
        "fn f<'a>(x: &'a f64) {}",
        "'0'; '.'; '\\''; '\\x30'; '\\u{30}'; b'0'; 7usize; 1..=2",
        'r###"0.1 " still raw 0.2"###; "escaped \\" 0.1"',
        "/*\n#[cfg(test)]\n*/ 1.0",
        "1. + 2.0e+1 + 4E3 + 0xFF_u8 + 0o7_u16 + 0b1_i32",
    )


def failing_cases() -> tuple[str, ...]:
    """Supply every required rejection and additional lexical boundary checks."""
    return (
        "0.3333333333333333",
        "0.1_f64",
        "0.1f32",
        "1e-7",
        "2.5e-3",
        "3.1_41",
        "1_000.1",
        "1.1e0",
        "0.1; // cited:",
        "0.1; // exact-ok:",
        "// cited-begin:",
        "2.0; // cited:",
        "2.0; // exact-ok:",
        "// cited-begin: source\n0.1\n// cited-end\n0.1",
        "0.1; // note: cited: x",
        "// exact-ok-begin:",
        "// exact-ok-begin: formula\n0.1\n// exact-ok-end\n0.1",
        '"// cited: source"; 0.1',
        "/* // cited: source */ 0.1",
        'r#"\n#[cfg(test)]\n"#; 0.1',
        "let x: f64 = 1..2; let y = 0.1;",
    )


def self_test() -> None:
    """Check passing forms, failing forms, and the exact diagnostic in memory."""
    for source in passing_cases():
        errors = check_text(source, "case.rs")
        if errors:
            raise AssertionError((source, errors))
    for source in failing_cases():
        if not check_text(source, "case.rs"):
            message = f"accepted forbidden source: {source!r}"
            raise AssertionError(message)
    expected = "case.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    if check_text("fn f() {\n0.3333333333333333;\n}", "case.rs") != [expected]:
        message = "decimal rejection diagnostic differs"
        raise AssertionError(message)
    print("check_exact_numbers self-test: ok")


def check_scope() -> int:
    """Check every declared path, failing closed for missing files."""
    errors: list[str] = []
    try:
        paths = (ROOT / "tools/exact_scope.txt").read_text(encoding="utf-8").splitlines()
        for path in paths:
            if not path:
                continue
            source = ROOT / path
            if not source.is_file():
                errors.append(f"{path}: scope path is not a file")
                continue
            errors.extend(check_text(source.read_text(encoding="utf-8"), path))
    except (OSError, UnicodeError) as error:
        errors.append(str(error))
    if errors:
        print("\n".join(errors))
        return 1
    print("check_exact_numbers: ok")
    return 0


def main() -> int:
    """Run the in-memory self-test or the repository scope check."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true", help="test the checker in memory")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return 0
    return check_scope()


if __name__ == "__main__":
    raise SystemExit(main())
