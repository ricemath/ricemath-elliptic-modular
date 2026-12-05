"""Keep the runnable example and public API documentation checked."""

import re
import subprocess
import sys
from pathlib import Path

import ricemath_elliptic_modular as em

ROOT = Path(__file__).resolve().parents[2]


def expected_output(document: str, example: str) -> str:
    """Read the nonempty text block immediately following the example marker."""
    match = re.search(
        rf"<!-- expected output of {re.escape(example)} -->\s*```text\n(.*?)```",
        document,
        re.DOTALL,
    )
    assert match is not None, f"missing output block for {example}"
    assert match[1].strip(), "empty expected output"
    return match[1]


def test_example_matches_python_and_c_documents() -> None:
    """Given the example, when run, then its output equals both documented blocks."""
    result = subprocess.run(  # Trusted repository example; no shell or external input.
        [sys.executable, str(ROOT / "python/examples/example.py")],
        check=True,
        capture_output=True,
        text=True,
        timeout=10,
        cwd=ROOT,
    )
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    expected = expected_output(document, "python/examples/example.py")
    assert result.stdout == expected
    assert result.stderr == ""
    assert expected == expected_output(
        (ROOT / "docs/c-api.md").read_text(encoding="utf-8"), "capi/examples/example.c"
    )


def test_document_sections_and_public_api() -> None:
    """Given the document, when inspected, then all required sections and exports exist."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    for section in ("Status", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example"):
        assert f"## {section}\n" in document
    api = document.split("## API\n", 1)[1].split("\n## ", 1)[0]
    names = re.findall(r"^\| `([^`]+)` \|", api, re.MULTILINE)
    assert set(names) == set(em.__all__)
    assert len(names) == len(em.__all__)
