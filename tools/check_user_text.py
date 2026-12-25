#!/usr/bin/env python3
"""Check that user-facing text has no internal work words.

Standard library only. Fails, with file and line, on:
  - "plan row" and "plan rows";
  - a task name: "ELLIPTIC-" followed by at least three more words in capitals joined by "-";
  - "Row " or "task " before a word in capitals that starts with "ELLIPTIC-".

Scanned: README.md, CHANGELOG.md, */README.md, python/README.md, wasm/js/README.md,
docs/*.md, docs/pages/, docs/guide/, docs/validation/ (Markdown, code blocks skipped),
the citation fields of spec/*.yaml (source, via, read, locator, note; the key row: is not
scanned), and the doc comments (/// and //!) of src/.

Not scanned: cobol/, PROVENANCE.md, PLAN.md, docs/planning/, docs/expansion/, docs/sources/
(COBOL names such as RM-...-OK are real names there).

Usage:
  python3 -I tools/check_user_text.py [--self-test]
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

# Work notes in docs/ that no page links to. They are not scanned by the check (they are not
# in the scanned folders), and this list records why each one stays as it is.
WORK_NOTES = {
    "docs/sverif/report.md": "validation work report of one run; no page links to it",
    "docs/sverif/expansion.md": "expansion planning table; no page links to it",
}

PLAN_ROW = re.compile(r"\bplan rows?\b", re.IGNORECASE)
TASK_NAME = re.compile(r"\bELLIPTIC-[A-Z0-9]+(?:-[A-Z0-9]+){2,}\b")
ROW_BEFORE_NAME = re.compile(r"\b(?:Row|task) ELLIPTIC-")

CITATION_KEYS = ("source", "via", "read", "locator", "note")
CITATION_LINE = re.compile(r"^\s*(?:-\s+)?(" + "|".join(CITATION_KEYS) + r"):\s*(.*)$")


def problems_in_line(text):
    """Return a list of (kind, message) for one line of text."""
    found = []
    if PLAN_ROW.search(text):
        found.append(("plan row", "the words 'plan row' are internal"))
    if TASK_NAME.search(text):
        found.append(("task name", "a task name is internal"))
    if ROW_BEFORE_NAME.search(text):
        found.append(("row or task name", "'Row' or 'task' before a task name is internal"))
    return found


def markdown_lines(path):
    """Yield (line_number, text) for lines outside fenced code blocks."""
    in_code = False
    for number, text in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if text.lstrip().startswith("```"):
            in_code = not in_code
            continue
        if not in_code:
            yield number, text


def citation_lines(path):
    for number, text in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        m = CITATION_LINE.match(text)
        if m:
            yield number, m.group(2)


def doc_comment_lines(path):
    for number, text in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        stripped = text.lstrip()
        if stripped.startswith("///") or stripped.startswith("//!"):
            yield number, stripped


def scanned_files():
    files = set()
    for name in ("README.md", "CHANGELOG.md", "python/README.md", "wasm/js/README.md"):
        files.add(ROOT / name)
    files.update(ROOT.glob("*/README.md"))
    files.update(p for p in ROOT.glob("docs/*.md") if p.relative_to(ROOT).as_posix() not in WORK_NOTES)
    for folder in ("docs/pages", "docs/guide", "docs/validation"):
        files.update((ROOT / folder).rglob("*.md"))
    return sorted(p for p in files if p.is_file())


def check_repo():
    failures = []
    for path in scanned_files():
        for number, text in markdown_lines(path):
            for _kind, message in problems_in_line(text):
                failures.append((path, number, message, text))
    for path in sorted((ROOT / "spec").glob("*.yaml")):
        for number, value in citation_lines(path):
            for _kind, message in problems_in_line(value):
                failures.append((path, number, message, value))
    for path in sorted((ROOT / "src").rglob("*.rs")):
        for number, text in doc_comment_lines(path):
            for _kind, message in problems_in_line(text):
                failures.append((path, number, message, text))
    return failures


def self_test():
    cases = [
        ("the source that the plan row DISC-3 names", False),
        ("see the plan rows of the work", False),
        ("ELLIPTIC-SVERIF-FIX-R3-1 is merged", False),
        ("Row ELLIPTIC-THETA-OF-TAU-MODULAR-TRANSFORM-0-2 is done", False),
        ("the task ELLIPTIC-PAGES-SAY-WHAT-A-USER-CAN-DO-TODAY", False),
        ("the COBOL routine RM-ABS-OK is real", True),
        ("NIST Digital Library of Mathematical Functions, chapters 22", True),
    ]
    # Each case gives True when the line should pass.
    failed = []
    for text, should_pass in cases:
        passed = not problems_in_line(text)
        if passed != should_pass:
            failed.append(text)
    expected_fail = [t for t, ok in cases if not ok]
    if not problems_in_line(expected_fail[0]) or not problems_in_line(expected_fail[1]):
        failed.append("plan row checks")
    if failed:
        print("self-test FAILED for: " + "; ".join(failed))
        return 1
    print("self-test ok: fails on 'plan row' and task names, passes on a COBOL name")
    return 0


def main(argv):
    if "--self-test" in argv:
        status = self_test()
        if status:
            return status
    failures = check_repo()
    for path, number, message, text in failures:
        print(f"{path.relative_to(ROOT).as_posix()}:{number}: {message}: {text.strip()}")
    if failures:
        print(f"user text check FAILED: {len(failures)} line(s)")
        return 1
    print("user text check ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
