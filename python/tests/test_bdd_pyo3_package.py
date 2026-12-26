"""Scenarios of features/pyo3_package.feature (one test per scenario, named after it).

pytest-bdd is not installed on the gate host and the gate is offline, so each scenario is a plain
pytest test; test_every_scenario_has_a_test keeps both pyo3 feature files and their tests in step.
"""

import importlib
import json
import math
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tomllib
import types

import pytest

ROOT = pathlib.Path(__file__).resolve().parents[2]
FEATURE = pathlib.Path(__file__).parent / "features" / "pyo3_package.feature"


def scenario_tests(feature: pathlib.Path) -> list[str]:
    """Test names of the scenarios of a feature file."""
    names = re.findall(r"^\s*Scenario:\s*(.+?)\s*$", feature.read_text(), re.MULTILINE)
    return ["test_" + re.sub(r"\W+", "_", name).strip("_").lower() for name in names]


def load_native_pyo3() -> types.ModuleType:
    """Import pyrmathellipticmodular._native_pyo3 from the folder that the gate builds it to."""
    folder = os.environ.get("RICEMATH_ELLIPTIC_MODULAR_PYO3_DIR")
    if not folder:
        pytest.skip("RICEMATH_ELLIPTIC_MODULAR_PYO3_DIR is not set (tools/gate.sh sets it)")
    package = importlib.import_module("pyrmathellipticmodular")
    if folder not in package.__path__:
        package.__path__.append(folder)
    return importlib.import_module("pyrmathellipticmodular._native_pyo3")


def test_every_scenario_has_a_test() -> None:
    """Given the pyo3 feature files, when their scenarios are listed, then each has a test."""
    features = {
        "pyo3_package": 3,
        "pyo3_errors": 2,
        "pyo3_parity": 3,
        "pyo3_functions": 2,
        "pyo3_import_switch": 1,
    }
    # Load the sibling test modules from this folder, whatever the pytest import mode is.
    folder = str(pathlib.Path(__file__).resolve().parent)
    if folder not in sys.path:
        sys.path.insert(0, folder)
    for feature, count in features.items():
        module = importlib.import_module(f"test_bdd_{feature}")
        names = scenario_tests(FEATURE.with_name(f"{feature}.feature"))
        assert len(names) == count
        for name in names:
            assert callable(getattr(module, name, None)), f"no test for scenario {name}"


def test_package_is_excluded_from_the_root_workspace() -> None:
    """Given the root Cargo.toml, when cargo metadata runs, then python/pyo3 is no member."""
    root = tomllib.loads((ROOT / "Cargo.toml").read_text())
    assert root["workspace"]["exclude"] == ["python/pyo3", "vendor/generated/num-core"]
    # cargo comes from PATH, as for every cargo step of tools/gate.sh.
    # A Python child runs cargo: the lint standard allows a subprocess of sys.executable only.
    assert shutil.which("cargo") is not None, "cargo is not on PATH"
    result = subprocess.run(
        [
            sys.executable,
            "-I",
            "-c",
            (
                "import shutil, subprocess, sys; sys.exit(subprocess.run([shutil.which('cargo'),"
                " 'metadata', '--format-version', '1', '--no-deps', '--offline']).returncode)"
            ),
        ],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
    )
    metadata = json.loads(result.stdout)
    package = (ROOT / "python" / "pyo3" / "Cargo.toml").resolve()
    manifests = {pathlib.Path(p["manifest_path"]).resolve() for p in metadata["packages"]}
    assert package not in manifests
    members = {m.split("#")[0] for m in metadata["workspace_members"]}
    assert not any("python/pyo3" in m for m in members)


def test_package_manifest_matches_the_rules() -> None:
    """Given python/pyo3/Cargo.toml, when parsed, then it follows the package rules."""
    root = tomllib.loads((ROOT / "Cargo.toml").read_text())
    package = tomllib.loads((ROOT / "python" / "pyo3" / "Cargo.toml").read_text())
    assert package["lib"]["crate-type"] == ["cdylib"]
    assert package["lib"]["name"] == "_native_pyo3"
    crate = package["dependencies"][root["package"]["name"]]
    assert (ROOT / "python" / "pyo3" / crate["path"]).resolve() == ROOT
    pyo3 = package["dependencies"]["pyo3"]
    assert re.fullmatch(r"=\d+\.\d+\.\d+", pyo3["version"])
    assert sorted(pyo3["features"]) == ["extension-module"]
    assert "numpy" not in package["dependencies"]
    assert package["workspace"]["lints"] == root["workspace"]["lints"]
    assert package["lints"] == {"workspace": True}
    assert (ROOT / "python" / "pyo3" / "Cargo.lock").is_file()
    assert "unsafe" not in (ROOT / "python" / "pyo3" / "src" / "lib.rs").read_text()


def test_native_module_imports() -> None:
    """Given the built package, when the module is imported, then the import succeeds."""
    native = load_native_pyo3()
    assert native.__name__ == "pyrmathellipticmodular._native_pyo3"
    assert sys.modules["pyrmathellipticmodular._native_pyo3"] is native
    assert native.ellipk(0.0) == pytest.approx(math.pi / 2)
