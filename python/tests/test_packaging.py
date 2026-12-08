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
    "windows-amd64",
)


def test_pyproject_builds_with_maturin_pyo3_abi3() -> None:
    """Given pyproject.toml, when parsed, then maturin builds the pyo3 module as abi3."""
    project = tomllib.loads((ROOT / "python" / "pyproject.toml").read_text(encoding="utf-8"))
    assert project["build-system"]["build-backend"] == "maturin"
    assert any(r.startswith("maturin") for r in project["build-system"]["requires"])
    maturin = project["tool"]["maturin"]
    assert maturin["bindings"] == "pyo3"
    assert maturin["module-name"] == "pyrmathellipticmodular._native_pyo3"
    assert any(feature.startswith("pyo3/abi3") for feature in maturin["features"])
    assert project["project"]["requires-python"] == ">=3.11"
    assert "setuptools" not in project.get("tool", {})


def test_wheels_workflow_uses_maturin_action_without_publish() -> None:
    """Given wheels.yml, when read, then maturin-action builds all platforms, no publish."""
    text = WORKFLOW.read_text(encoding="utf-8")
    assert re.search(r"uses: PyO3/maturin-action@[0-9a-f]{40} ", text)
    assert "cibuildwheel" not in text
    names = set(re.findall(r"^\s*- name: ([\w-]+)$", text, re.MULTILINE))
    assert set(PLATFORMS) <= names, f"missing platforms {set(PLATFORMS) - names}"
    assert not re.search(r"secrets\.|publish|upload\s|twine|id-token", text.split("\n", 4)[-1])
    for line in re.findall(r"uses: (\S+)", text):
        assert re.fullmatch(r"[\w./-]+@[0-9a-f]{40}", line), f"action not pinned: {line}"
