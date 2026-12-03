"""Check Python calls against hex bits emitted by one native Rust core run."""

import ast
import ctypes as ct
import inspect
import os
import re
import struct
import subprocess
import sys
from dataclasses import FrozenInstanceError, astuple
from pathlib import Path

import pytest
import ricemath_elliptic_modular as em
from ricemath_elliptic_modular import _functions, _native

ROOT = Path(__file__).resolve().parents[2]
NAMES = re.findall(r'c"(\w+)"', (ROOT / "wasm/src/lib.rs").read_text().split("/// Why")[0])
RESULTS = Path(os.environ["RICEMATH_ELLIPTIC_MODULAR_RESULTS"]).read_text().splitlines()


@pytest.mark.parametrize("name", _functions.FUNCTIONS)
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_core_bits(name: str, suffix: str) -> None:
    """Given Rust results, when calling Python, then at least two inputs match bits."""
    count = 0
    for line in RESULTS:
        row = line.split("\t")
        if row[0] != "R" or NAMES[int(row[2])] != name:
            continue
        if row[1] != ("f32" if suffix else "f64") or row[6] != "0":
            continue
        args = [struct.unpack("<d", bytes.fromhex(v)[::-1])[0] for v in row[4].split(",")]
        result = getattr(em, name + suffix)(*args)
        values = astuple(result) if hasattr(result, "__dataclass_fields__") else (result,)
        expected = [struct.unpack("<d", bytes.fromhex(v)[::-1])[0] for v in row[5].split(",")]
        fmt = "<f" if suffix else "<d"
        assert [struct.pack(fmt, v) for v in values] == [struct.pack(fmt, v) for v in expected]
        count += 1
    assert count >= 2


def test_surface() -> None:
    """Given the package, when inspecting it, then stubs and version agree."""
    tree = ast.parse((ROOT / "python/ricemath_elliptic_modular/__init__.pyi").read_text())
    declarations = {n.name: n for n in tree.body if isinstance(n, (ast.FunctionDef, ast.ClassDef))}
    declarations.update(
        {a.asname or a.name: n for n in tree.body if isinstance(n, ast.ImportFrom) for a in n.names}
    )
    for name in em.__all__:
        assert name in declarations
        if name in _functions.EXPORTED:
            assert [a.arg for a in declarations[name].args.args] == list(
                inspect.signature(getattr(em, name)).parameters
            )
    assert em.__version__ == re.search(r'version = "([^"]+)"', (ROOT / "Cargo.toml").read_text())[1]
    result = em.jacobi_sn_cn_dn(0, 0.5)
    with pytest.raises(FrozenInstanceError):
        result.sn = 2
    with pytest.raises(TypeError):
        em.ellipk(0.2, unexpected=0.1)
    assert em.ellipk(m=0.2) == em.ellipk(0.2)


@pytest.mark.parametrize(("name", "args"), [("ellipk", (2,)), ("jacobi_sn", (0.3, 2))])
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_error(name: str, args: tuple[float, ...], suffix: str) -> None:
    """Given invalid input, when calling Python, then the C detail is preserved."""
    detail, out = _native.ErrorDetail(), (_native.Real32 if suffix else ct.c_double)()
    code = getattr(_native.LIB, "rm_elliptic_" + name + suffix)(
        *args, ct.byref(out), ct.byref(detail)
    )
    with pytest.raises(em.InvalidInputError) as caught:
        getattr(em, name + suffix)(*args)
    error = caught.value
    assert isinstance(error, ValueError)
    assert (error.status, error.name, error.reason, error.position) == (
        code,
        detail.field.decode(),
        detail.reason.decode(),
        (code >> 8) - 1,
    )
    assert error.kind == 1
    assert error.kind_name == "invalid_input"


def test_missing_library(tmp_path: Path) -> None:
    """Given a missing explicit library, when importing, then the loader explains both paths."""
    missing = str(tmp_path / "absent.so")
    run = subprocess.run(
        [sys.executable, "-c", "import ricemath_elliptic_modular"],
        env={**os.environ, "RICEMATH_ELLIPTIC_MODULAR_LIB": missing},
        capture_output=True,
        text=True,
        check=False,
    )
    assert run.returncode != 0
    assert "LibraryNotFoundError" in run.stderr
    assert missing in run.stderr
    assert "target/release" in run.stderr
