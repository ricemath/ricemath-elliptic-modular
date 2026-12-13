"""Keep the PyPI readme of the package runnable and free of repository-only text."""

import contextlib
import io
import re
import runpy
import tomllib
from pathlib import Path

import pyrmathellipticmodular

ROOT = Path(__file__).resolve().parents[2]
README = ROOT / "python" / "README.md"
FORBIDDEN = ("factory-progress", "dev-0", "owner", "path/to/")


def readme_text() -> str:
    """Read python/README.md."""
    return README.read_text(encoding="utf-8")


def example_pairs(text: str) -> list[tuple[str, str]]:
    """Return each python block with the text block that follows it."""
    pairs = re.findall(r"```python\n(.*?)```\s*(?:Output:\s*)?```text\n(.*?)```", text, re.DOTALL)
    assert pairs, "missing python example or its output block"
    return pairs


def run_example(code: str, tmp_path: Path) -> str:
    """Run one example as a script and return what it prints."""
    script = tmp_path / "readme_example.py"
    script.write_text(code, encoding="utf-8")
    printed = io.StringIO()
    with contextlib.redirect_stdout(printed):
        runpy.run_path(str(script), run_name="__main__")
    return printed.getvalue()


def test_every_readme_example_prints_the_documented_output(tmp_path: Path) -> None:
    """Given the readme examples, when each is run, then its output equals the block after it."""
    text = readme_text()
    pairs = example_pairs(text)
    assert len(pairs) == len(re.findall(r"^```python$", text, re.MULTILINE))
    for code, expected in pairs:
        assert expected.strip(), "empty output block"
        assert run_example(code, tmp_path) == expected, code


def test_each_public_function_has_a_complete_section() -> None:
    """Given the public functions, when the readme is read, then each has all its parts."""
    text = readme_text()
    names = sorted(
        n for n in pyrmathellipticmodular.__all__ if n[0].islower() and not n.endswith("_f32")
    )
    assert len(names) > 50
    for name in names:
        assert f"### `{name}`\n" in text, name
        section = text.split(f"### `{name}`\n", 1)[1].split("\n### ", 1)[0].split("\n## ", 1)[0]
        for label in ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"):
            assert f"**{label}:**" in section, (name, label)
        assert f"`{name}_f32`" in section, name
        assert f"[`{name}`](#{name})" in text, name


def test_readme_sections_in_order() -> None:
    """Given the readme, when read, then the title and sections are in the given order."""
    text = readme_text()
    assert text.startswith("# pyrmathellipticmodular\n")
    sections = re.findall(r"^## (.+)$", text, re.MULTILINE)
    assert sections == [
        "Install",
        "Quick start",
        "Functions",
        "Errors",
        "Number types",
        "Accuracy",
        "Release notes",
        "Help",
    ]
    install = text.split("## Install\n", 1)[1].split("\n## ", 1)[0]
    assert "pip install pyrmathellipticmodular" in install
    assert "<!-- user-page -->" in text.rsplit("\n", 2)[-2] + text[-40:]
    assert "justanyone.com" in text
    assert "MIT" in text
    assert "Apache" in text


def test_readme_links_are_absolute_and_text_is_clean() -> None:
    """Given the readme, when read, then each link is absolute and no repository text occurs."""
    text = readme_text()
    links = re.findall(r"\]\(([^)]*)\)", text) + re.findall(r"<(\w+:[^>]*)>", text)
    assert links, "the readme has no link"
    for link in links:
        assert link.startswith(("https://", "#")), f"link is not absolute: {link}"
        if link.startswith("#"):
            assert f"### `{link[1:]}`" in text, f"no section for {link}"
    for word in (*FORBIDDEN, "ctypes", "pyo3", "PLAN.md", "fixture"):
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
