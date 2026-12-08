"""Keep the PyPI readme of the package runnable and free of repository-only text."""

import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
README = ROOT / "python" / "README.md"
FORBIDDEN = ("factory-progress", "dev-0", "owner", "path/to/")


def readme_text() -> str:
    """Read python/README.md."""
    return README.read_text(encoding="utf-8")


def example_and_output(text: str) -> tuple[str, str]:
    """Return the first python block and the first text block after it."""
    match = re.search(r"```python\n(.*?)```.*?```text\n(.*?)```", text, re.DOTALL)
    assert match is not None, "missing python example or its output block"
    return match[1], match[2]


def test_readme_example_prints_the_documented_output() -> None:
    """Given the readme example, when run, then its output equals the block after it."""
    code, expected = example_and_output(readme_text())
    assert expected.strip(), "empty output block"
    path = os.pathsep.join(filter(None, [str(ROOT / "python"), os.environ.get("PYTHONPATH")]))
    result = subprocess.run(
        [sys.executable, "-c", code],
        check=False,
        capture_output=True,
        text=True,
        timeout=20,
        cwd=ROOT,
        env={**os.environ, "PYTHONPATH": path},
    )
    assert result.returncode == 0, result.stderr
    assert result.stderr == ""
    assert result.stdout == expected


def test_readme_sections_in_order() -> None:
    """Given the readme, when read, then the title and sections are in the given order."""
    text = readme_text()
    assert text.startswith("# pyrmathellipticmodular\n")
    sections = re.findall(r"^## (.+)$", text, re.MULTILINE)
    assert sections == [
        "Install",
        "Example",
        "What you can calculate",
        "Errors and number types",
        "Accuracy",
        "Rust core",
        "Licence",
    ]
    install = text.split("## Install\n", 1)[1].split("\n## ", 1)[0]
    assert "pip install pyrmathellipticmodular" in install
    assert "https://crates.io/crates/ricemath-elliptic-modular" in text
    assert "MIT OR Apache-2.0" in text.split("## Licence\n", 1)[1]


def test_readme_links_are_absolute_and_text_is_clean() -> None:
    """Given the readme, when read, then each link is absolute and no repository text occurs."""
    text = readme_text()
    links = re.findall(r"\]\(([^)]*)\)", text) + re.findall(r"<(\w+:[^>]*)>", text)
    assert links, "the readme has no link"
    for link in links:
        assert link.startswith("https://"), f"link is not absolute: {link}"
    for word in FORBIDDEN:
        assert word not in text, f"the readme contains {word!r}"


def test_pyproject_uses_the_readme_and_has_urls() -> None:
    """Given pyproject.toml, when parsed, then it uses README.md and has the four urls."""
    source = (ROOT / "python" / "pyproject.toml").read_text(encoding="utf-8")
    assert re.search(r'^readme = "README\.md"$', source, re.MULTILINE)
    project = tomllib.loads(source)["project"]
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= 120
    urls = project["urls"]
    for key in ("Homepage", "Documentation", "Repository", "Issues"):
        assert urls[key].startswith("https://github.com/ricemath/ricemath-elliptic-modular")


def test_python_guide_has_install_and_no_unpublished_text() -> None:
    """Given docs/python.md, when read, then Install has pip and a source build."""
    document = (ROOT / "docs" / "python.md").read_text(encoding="utf-8")
    install = document.split("## Install\n", 1)[1].split("\n## ", 1)[0]
    assert "pip install pyrmathellipticmodular" in install
    assert "maturin build" in install
    assert "not published" not in document.lower()
