"""The maturin build configuration and the wheels workflow."""

import re
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
WORKFLOW = ROOT / ".github" / "workflows" / "wheels.yml"
PLATFORMS = (
    "linux-x86_64",
    "linux-aarch64",
    "macos-x86_64",
    "macos-arm64",
    "windows-x64",
)


def test_pyproject_builds_with_maturin_pyo3_abi3() -> None:
    """Given pyproject.toml, when parsed, then maturin builds the pyo3 module as abi3."""
    project = tomllib.loads((ROOT / "python" / "pyproject.toml").read_text(encoding="utf-8"))
    assert project["build-system"]["build-backend"] == "maturin"
    assert any(r.startswith("maturin") for r in project["build-system"]["requires"])
    maturin = project["tool"]["maturin"]
    assert maturin["bindings"] == "pyo3"
    assert maturin["module-name"] == "pyrmathellipticmodular._native_pyo3"
    assert not any(feature.startswith("pyo3/abi3") for feature in maturin["features"])
    cargo = tomllib.loads((ROOT / "python" / "pyo3" / "Cargo.toml").read_text(encoding="utf-8"))
    assert cargo["features"]["default"] == ["abi3"]
    assert cargo["features"]["abi3"] == ["pyo3/abi3-py311"]
    assert cargo["features"]["free-threaded"] == []
    assert project["project"]["requires-python"] == ">=3.11"
    assert "setuptools" not in project.get("tool", {})


def test_wheels_workflow_publishes_only_on_py_tag() -> None:
    """Given wheels.yml, then maturin-action builds all platforms and only publish publishes."""
    text = WORKFLOW.read_text(encoding="utf-8")
    assert "python -m maturin build" in text
    assert "cibuildwheel" not in text
    names = set(re.findall(r"^\s*- \{ name: ([\w-]+),", text, re.MULTILINE))
    assert set(PLATFORMS) <= names, f"missing platforms {set(PLATFORMS) - names}"
    assert not re.search(r"secrets\.|twine", text)
    jobs = re.split(r"^  (?=[a-z][a-z-]*:\s*$)", text, flags=re.MULTILINE)[1:]
    publish = [j for j in jobs if j.startswith("publish:")]
    assert len(publish) == 1
    assert "needs: wheels" in publish[0]
    assert "startsWith(github.ref, 'refs/tags/py-v')" in publish[0]
    assert "id-token: write" in publish[0]
    others = [j for j in jobs if j is not publish[0]]
    assert all("id-token" not in j and "gh-action-pypi-publish" not in j for j in others)
    for line in re.findall(r"uses: (\S+)", text):
        assert re.fullmatch(r"[\w./-]+@[0-9a-f]{40}", line), f"action not pinned: {line}"
