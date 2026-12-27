"""The maturin build configuration and the wheels workflow."""

import re
import subprocess
import sys
import tomllib
import zipfile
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


def assert_wheel_workflow_licences(text: str) -> None:
    """Require staging in every wheel build and validation in both wheel jobs."""
    build_positions = [match.start() for match in re.finditer(r"maturin build", text)]
    assert len(build_positions) == 3, "expected Linux, native, and free-threaded wheel builds"
    for position in build_positions:
        run_start = text.rfind("run: |", 0, position)
        assert run_start >= 0 and "tools/python/stage_licences.sh" in text[run_start:position]
    wheels_job = text.split("  wheels:", 1)[1].split("  sdist:", 1)[0]
    free_threaded_job = text.split("  freethreaded:", 1)[1].split("  publish:", 1)[0]
    for job in (wheels_job, free_threaded_job):
        assert "tools/python/check_wheel_licences.py wheelhouse" in job
        assert job.index("tools/python/check_wheel_licences.py") < job.index("actions/upload-artifact@")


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


def test_wheel_workflow_stages_and_checks_licences() -> None:
    """Given wheel workflow, when a build omits licence staging, then validation refuses it."""
    text = WORKFLOW.read_text(encoding="utf-8")
    assert_wheel_workflow_licences(text)
    changed = text.replace("bash tools/python/stage_licences.sh", "", 1)
    try:
        assert_wheel_workflow_licences(changed)
    except AssertionError:
        pass
    else:
        raise AssertionError("workflow validator accepted a wheel build without licence staging")


def test_wheel_licence_checker_requires_matching_dist_info_files(tmp_path: Path) -> None:
    """Given a wheel, when its licence text matches after newline normalization, then check passes."""
    wheel_dir = tmp_path / "wheelhouse"
    wheel_dir.mkdir()
    wheel = wheel_dir / "sample-1.0-py3-none-any.whl"
    with zipfile.ZipFile(wheel, "w") as archive:
        for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
            contents = (ROOT / name).read_bytes().replace(b"\n", b"\r\n")
            archive.writestr(f"sample-1.0.dist-info/licenses/{name}", contents)
    result = subprocess.run(
        [sys.executable, "-I", str(ROOT / "tools/python/check_wheel_licences.py"), str(wheel_dir)],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=False,
    )
    assert result.returncode == 0, result.stderr

    with zipfile.ZipFile(wheel, "w") as archive:
        archive.writestr("sample-1.0.dist-info/licenses/LICENSE-MIT", b"changed\n")
    result = subprocess.run(
        [sys.executable, "-I", str(ROOT / "tools/python/check_wheel_licences.py"), str(wheel_dir)],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=False,
    )
    assert result.returncode != 0
