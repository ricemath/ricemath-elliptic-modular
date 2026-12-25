"""Check that user-facing text has no internal work words.

Standard library only. Fails, with file and line, on:
  - "plan row" and "plan rows";
  - a task name: "ELLIPTIC-" followed by at least three more words in
    capitals joined by "-";
  - "Row " or "task " before a word in capitals that starts with "ELLIPTIC-".

Scanned: README.md, CHANGELOG.md, */README.md, python/README.md,
wasm/js/README.md, docs/*.md, docs/pages/, docs/guide/, docs/validation/
(Markdown, code blocks skipped), the citation fields of spec/*.yaml (source,
via, read, locator, note; the key row: is not scanned), and the doc comments
(/// and //!) of src/.

Not scanned: cobol/, PROVENANCE.md, PLAN.md, docs/planning/, docs/expansion/,
docs/sources/ (COBOL names such as RM-...-OK are real names there).

Usage:
  python3 -I tools/check_user_text.py [--self-test]
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

# Work notes in docs/ that no page links to. They are outside the scanned
# folders, and this list records why each one stays as it is.
WORK_NOTES = {
    "docs/sverif/report.md": "validation work report of one run; no page links to it",
    "docs/sverif/expansion.md": "expansion planning table; no page links to it",
}

PLAN_ROW = re.compile(r"\bplan rows?\b", re.IGNORECASE)
TASK_NAME = re.compile(r"\bELLIPTIC-[A-Z0-9]+(?:-[A-Z0-9]+){2,}\b")
ROW_BEFORE_NAME = re.compile(r"\b(?:Row|task) ELLIPTIC-")

CITATION_KEYS = ("source", "via", "read", "locator", "note")
CITATION_LINE = re.compile(
    r"^\s*(?:-\s+)?(" + "|".join(CITATION_KEYS) + r"):\s*(.*)$"
)


def problems_in_line(text: str) -> list[str]:
    """Return a message for each internal-word problem in one line of text."""
    found = []
    if PLAN_ROW.search(text):
        found.append("the words 'plan row' are internal")
    if TASK_NAME.search(text):
        found.append("a task name is internal")
    if ROW_BEFORE_NAME.search(text):
        found.append("'Row' or 'task' before a task name is internal")
    return found


def markdown_lines(path: Path) -> list[tuple[int, str]]:
    """Return (line number, text) for lines outside fenced code blocks."""
    lines = []
    in_code = False
    text_lines = path.read_text(encoding="utf-8").splitlines()
    for number, text in enumerate(text_lines, 1):
        if text.lstrip().startswith("```"):
            in_code = not in_code
        elif not in_code:
            lines.append((number, text))
    return lines


def citation_lines(path: Path) -> list[tuple[int, str]]:
    """Return (line number, value) for each citation field of a spec file."""
    lines = []
    text_lines = path.read_text(encoding="utf-8").splitlines()
    for number, text in enumerate(text_lines, 1):
        match = CITATION_LINE.match(text)
        if match:
            lines.append((number, match.group(2)))
    return lines


def doc_comment_lines(path: Path) -> list[tuple[int, str]]:
    """Return (line number, text) for each doc comment line of a Rust file."""
    lines = []
    text_lines = path.read_text(encoding="utf-8").splitlines()
    for number, text in enumerate(text_lines, 1):
        stripped = text.lstrip()
        if stripped.startswith(("///", "//!")):
            lines.append((number, stripped))
    return lines


def scanned_files() -> list[Path]:
    """Return the Markdown files that the check reads."""
    files = set()
    for name in ("README.md", "CHANGELOG.md",
                 "python/README.md", "wasm/js/README.md"):
        files.add(ROOT / name)
    files.update(ROOT.glob("*/README.md"))
    for path in ROOT.glob("docs/*.md"):
        if path.relative_to(ROOT).as_posix() not in WORK_NOTES:
            files.add(path)
    for folder in ("docs/pages", "docs/guide", "docs/validation"):
        files.update((ROOT / folder).rglob("*.md"))
    return sorted(p for p in files if p.is_file())


def check_repo() -> list[tuple[Path, int, str, str]]:
    """Return (path, line, message, text) for each problem in the repository."""
    failures = []
    for path in scanned_files():
        for number, text in markdown_lines(path):
            for message in problems_in_line(text):
                failures.append((path, number, message, text))
    for path in sorted((ROOT / "spec").glob("*.yaml")):
        for number, value in citation_lines(path):
            for message in problems_in_line(value):
                failures.append((path, number, message, value))
    for path in sorted((ROOT / "src").rglob("*.rs")):
        for number, text in doc_comment_lines(path):
            for message in problems_in_line(text):
                failures.append((path, number, message, text))
    return failures


def self_test() -> int:
    """Check that the rules fail on internal words and pass on a COBOL name."""
    must_fail = [
        "the source that the plan row DISC-3 names",
        "see the plan rows of the work",
        "ELLIPTIC-SVERIF-FIX-R3-1 is merged",
        "Row ELLIPTIC-THETA-OF-TAU-MODULAR-TRANSFORM-0-2 is done",
        "the task ELLIPTIC-PAGES-SAY-WHAT-A-USER-CAN-DO-TODAY",
    ]
    must_pass = [
        "the COBOL routine RM-ABS-OK is real",
        "NIST Digital Library of Mathematical Functions, chapters 22",
    ]
    failed = [t for t in must_fail if not problems_in_line(t)]
    failed += [t for t in must_pass if problems_in_line(t)]
    if failed:
        print("self-test FAILED for: " + "; ".join(failed))
        return 1
    print("self-test ok: fails on 'plan row' and task names, "
          "passes on a COBOL name")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test when asked, then check the repository."""
    if "--self-test" in argv:
        status = self_test()
        if status:
            return status
    failures = check_repo()
    for path, number, message, text in failures:
        rel = path.relative_to(ROOT).as_posix()
        print(f"{rel}:{number}: {message}: {text.strip()}")
    if failures:
        print(f"user text check FAILED: {len(failures)} line(s)")
        return 1
    print("user text check ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
