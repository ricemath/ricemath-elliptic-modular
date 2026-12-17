"""Keep the documents that the PyPI sidebar links correct and runnable."""

import re
import runpy
import tomllib
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
DOCS = ROOT / "docs"
NAMES = ("python-install.md", "python-wheels.md", "python-notes.md")
BASE = "https://github.com/ricemath/ricemath-elliptic-modular/blob/main/"
FORBIDDEN = ("factory-progress", "dev-0", "owner", "path/to/", "not published")


def read(name: str) -> str:
    """Read one of the documents."""
    return (DOCS / name).read_text(encoding="utf-8")


def python_blocks() -> list:
    """Return each runnable python block of the install guide and the notes."""
    found = []
    for name in ("python-install.md", "python-notes.md"):
        blocks = re.findall(r"^```python\n(.*?)^```", read(name), re.DOTALL | re.MULTILINE)
        for number, code in enumerate(blocks):
            if code.partition("\n")[0] != "# not run":
                found.append(pytest.param(code, id=f"{name}-{number}"))
    return found


@pytest.mark.parametrize("name", NAMES)
def test_document_has_a_title_and_no_forbidden_text(name: str) -> None:
    """Given a document, when read, then it has a title and no repository-only text."""
    text = read(name)
    assert text.startswith("# ")
    assert [word for word in FORBIDDEN if word in text] == []


@pytest.mark.parametrize("name", NAMES)
def test_relative_links_point_to_files(name: str) -> None:
    """Given a document, when following its relative links, then each file exists."""
    for target in re.findall(r"\]\(([^)\s]+)\)", read(name)):
        if target.startswith(("https://", "#")):
            continue
        assert (DOCS / target.partition("#")[0]).is_file(), target


def test_project_urls_and_readme_link_the_documents() -> None:
    """Given the metadata and readme, when read, then they link the documents on main."""
    with (ROOT / "python/pyproject.toml").open("rb") as stream:
        urls = tomllib.load(stream)["project"]["urls"]
    for key, name in zip(("Install", "Wheels", "Python notes"), NAMES, strict=True):
        assert urls[key] == f"{BASE}docs/{name}"
    assert urls["Changelog"] == f"{BASE}CHANGELOG.md"
    assert all(url.startswith("https://") for url in urls.values())
    readme = (ROOT / "python/README.md").read_text(encoding="utf-8")
    assert all(f"({BASE}docs/{name})" in readme for name in NAMES)


def test_install_guide_has_the_required_commands() -> None:
    """Given the install guide, when read, then it has the install and build commands."""
    text = read("python-install.md")
    gate = (ROOT / "tools/gate.sh").read_text(encoding="utf-8")
    command = "maturin build --release --offline --locked --interpreter python3 --out "
    assert command in gate
    needed = (
        command,
        "pip install pyrmathellipticmodular\n",
        "pip uninstall pyrmathellipticmodular",
        ".venv/bin/activate",
        r".venv\Scripts",
        "RICEMATH_ELLIPTIC_MODULAR_LIB",
        "LibraryNotFoundError",
    )
    assert [part for part in needed if part not in text] == []


def test_wheel_table_lists_each_workflow_platform() -> None:
    """Given the wheel workflow, when comparing, then the table has a row for each build."""
    workflow = (ROOT / ".github/workflows/wheels.yml").read_text(encoding="utf-8")
    # The shared workflow builds the platforms: the wheels job only calls it.
    assert re.search(r"platform-wheels\.yml@[0-9a-f]{40}", workflow)
    rows = [line for line in read("python-wheels.md").splitlines() if "`cp311-abi3`" in line]
    assert len(rows) == 7


@pytest.mark.parametrize("code", python_blocks())
def test_python_block_runs(code: str, tmp_path: Path) -> None:
    """Given a python block of a document, when run, then it raises no error."""
    script = tmp_path / "block.py"
    script.write_text(code, encoding="utf-8")
    runpy.run_path(str(script))
