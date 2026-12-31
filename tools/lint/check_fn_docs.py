"""Require standard rustdoc sections on public functions under src/**/*.rs.

Run from any directory. An optional repository root supports isolated tests.
Only unrestricted pub functions are checked, including const and async methods.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

FUNCTION = re.compile(r"\bpub\s+(?:(?:const|async|unsafe|extern)\s+)*fn\s+\w+[^;{]*")
TRIVIA = re.compile(
    r'//[^\n]*|/\*.*?\*/|r(?P<hashes>\#*)".*?"(?P=hashes)|"(?:\\.|[^"\\])*"'
    r"|\x27(?:\\.|[^\x27\\])\x27",
    re.DOTALL,
)
DOCS = re.compile(r"(?P<docs>(?:^[ \t]*///[^\n]*\n)+)(?:\s*#\[[^\]]*\])*\s*\Z", re.MULTILINE)
RESULT = re.compile(r"->\s*(?:\w+::)*Result\s*<")


def sections(docs: str) -> set[str]:
    """Return level-one headings outside fenced examples."""
    found: set[str] = set()
    fence = ""
    for line in docs.splitlines():
        text = line.lstrip().removeprefix("///").strip()
        if text.startswith(("```", "~~~")):
            marker = text[:3]
            if not fence:
                fence = marker
            elif marker == fence:
                fence = ""
        elif not fence and text.startswith("# "):
            found.add(text[2:].strip())
    return found


def missing_sections(source: str) -> list[tuple[int, list[str]]]:
    """Return function lines and missing headings, ignoring comments and literals."""
    code = TRIVIA.sub(lambda match: re.sub(r"[^\n]", " ", match[0]), source)
    faults: list[tuple[int, list[str]]] = []
    for match in FUNCTION.finditer(code):
        docs = DOCS.search(source[:match.start()])
        found = sections(docs["docs"]) if docs else set()
        required = ["Usage", "Examples", "See also"]
        # Inspect the return type, not Result occurrences in parameter types.
        signature = match[0]
        start = signature.index("(")
        depth = 1
        end = start + 1
        while depth and end < len(signature):
            depth += (signature[end] == "(") - (signature[end] == ")")
            end += 1
        returns = signature[end:]
        if RESULT.match(returns.lstrip()):
            required.append("Errors")
        missing = [f"# {name}" for name in required if name not in found]
        if missing:
            faults.append((source.count("\n", 0, match.start()) + 1, missing))
    return faults


def main(root: Path) -> int:
    """Check all Rust source files and print actionable diagnostics."""
    faults = 0
    for path in sorted((root / "src").rglob("*.rs")):
        # Generated forms inherit documentation from their plain function.
        if "generated" in path.relative_to(root / "src").parts:
            continue
        for line, missing in missing_sections(path.read_text(encoding="utf-8")):
            headings = ", ".join(missing)
            print(f"{path.relative_to(root).as_posix()}:{line}: missing {headings}")
            faults += 1
    return int(faults > 0)


if __name__ == "__main__":
    sys.exit(main(Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parents[2]))
