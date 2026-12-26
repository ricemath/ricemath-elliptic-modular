"""Scenarios of features/pyo3_import_switch.feature (one test per scenario, named after it).

Each import runs in a child interpreter, so the package of this process stays as it is.
pytest-bdd is not installed on the gate host, so each scenario is a plain pytest test.
"""

import os
import pathlib
import subprocess
import sys

import pytest

PYTHON = pathlib.Path(__file__).resolve().parents[1]


def child(*extra: str) -> list[str]:
    """Output lines of a child interpreter that imports the package."""
    result = subprocess.run(
        # The child imports the package with the extra folders as its search path, then names
        # the module of each public function.
        [
            sys.executable,
            "-I",
            "-c",
            """
import importlib.util, inspect, os, sys
python = os.environ["CHILD_PYTHON"]
extra = [f for f in os.environ["CHILD_EXTRA"].split(os.pathsep) if f]
sys.path.insert(0, python)
init = python + "/pyrmathellipticmodular/__init__.py"
spec = importlib.util.spec_from_file_location(
    "pyrmathellipticmodular", init,
    submodule_search_locations=[python + "/pyrmathellipticmodular", *extra])
package = importlib.util.module_from_spec(spec)
sys.modules["pyrmathellipticmodular"] = package
spec.loader.exec_module(package)
from pyrmathellipticmodular._table import FUNCTIONS
names = [n + s for n in FUNCTIONS for s in ("", "_f32")]
origins = {getattr(package, n).__module__ or "builtin" for n in names}
print(type(package._backend).__name__ if package._backend else "ctypes", sorted(origins))
native = sys.modules.get("pyrmathellipticmodular._native_pyo3")
same = native is not None
same = same and all(inspect.unwrap(getattr(package, n)) is getattr(native, n) for n in names)
print(same)
print(package.ellipk(0.25), package.EllipticModularError.__module__)
""",
        ],
        capture_output=True,
        text=True,
        check=True,
        env=os.environ | {"CHILD_PYTHON": str(PYTHON), "CHILD_EXTRA": os.pathsep.join(extra)},
        timeout=30,
    )
    return result.stdout.splitlines()


def test_import_falls_back_to_ctypes() -> None:
    """Given _native_pyo3 present or not, when the package imports, then the source follows."""
    folder = os.environ.get("RICEMATH_ELLIPTIC_MODULAR_PYO3_DIR")
    if not folder:
        pytest.skip("RICEMATH_ELLIPTIC_MODULAR_PYO3_DIR is not set (tools/gate.sh sets it)")
    backend, same, value = child(folder)
    assert backend.startswith("module")
    assert same == "True"
    assert value.endswith("pyrmathellipticmodular._native_pyo3") or "_native_pyo3" in value
    backend, same, fallback = child()
    assert backend == "ctypes ['pyrmathellipticmodular._functions']"
    assert same == "False"
    assert fallback.endswith("pyrmathellipticmodular._errors")
    # Both sources give the same value.
    assert value.split()[0] == fallback.split()[0]
