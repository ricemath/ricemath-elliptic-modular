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


@pytest.mark.parametrize("name", list(_functions.FUNCTIONS)[:25])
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
    declarations: dict[str, ast.AST] = {
        n.name: n for n in tree.body if isinstance(n, (ast.FunctionDef, ast.ClassDef))
    }
    declarations.update(
        {a.asname or a.name: n for n in tree.body if isinstance(n, ast.ImportFrom) for a in n.names}
    )
    for name in em.__all__:
        assert name in declarations
        if name in _functions.EXPORTED:
            node = declarations[name]
            assert isinstance(node, ast.FunctionDef)
            function = getattr(em, name)
            assert function.__doc__
            assert function.__signature__ == inspect.signature(function)
            assert [a.arg for a in node.args.args] == list(
                inspect.signature(getattr(em, name)).parameters
            )
    version = re.search(r'version = "([^"]+)"', (ROOT / "Cargo.toml").read_text())
    assert version is not None
    assert em.__version__ == version[1]
    for name, result_type, arg_types in _native.PROTOTYPES:
        function = getattr(_native.LIB, name)
        assert function.restype == result_type
        assert function.argtypes == arg_types
    result = em.jacobi_sn_cn_dn(0, 0.5)
    with pytest.raises(FrozenInstanceError):
        result.__setattr__("sn", 2)
    kwargs = {"unexpected": 0.1}
    with pytest.raises(TypeError):
        em.ellipk(0.2, **kwargs)
    assert em.ellipk(m=0.2) == em.ellipk(0.2)


@pytest.mark.parametrize(("name", "args"), [("ellipk", (2,)), ("jacobi_sn", (0.3, 2))])
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_error(name: str, args: tuple[float, ...], suffix: str) -> None:
    """Given invalid input, when calling Python, then the C detail is preserved."""
    detail, out = _native.ErrorDetail(), (ct.c_float if suffix else ct.c_double)()
    code = getattr(_native.LIB, "rm_elliptic_" + name + suffix)(
        *args, ct.byref(out), ct.byref(detail)
    )
    with pytest.raises(em.InvalidInputError) as caught:
        getattr(em, name + suffix)(*args)
    error = caught.value
    assert isinstance(error, ValueError)
    assert error.status == code
    assert error.position == (code >> 8) - 1
    assert error.name == detail.field.decode()
    assert error.reason == detail.reason.decode()
    assert error.kind == 1
    assert error.kind_name == "invalid_input"


def test_missing_library(tmp_path: Path) -> None:
    """Given a missing explicit library, when importing, then the loader explains both paths."""
    missing = str(tmp_path / "absent.so")
    run = subprocess.run(
        [sys.executable, "-c", "import ricemath_elliptic_modular"],
        env=os.environ | {"RICEMATH_ELLIPTIC_MODULAR_LIB": missing},
        capture_output=True,
        text=True,
        check=False,
    )
    assert run.returncode != 0
    assert "LibraryNotFoundError" in run.stderr
    assert missing in run.stderr
    assert "target/release" in run.stderr


@pytest.mark.parametrize(
    ("status", "cls"),
    [
        (1, em.InvalidInputError),
        (2, em.UnsupportedError),
        (3, em.NoValueError),
        (4, em.NoConvergenceError),
        (5, em.NullPointerError),
        (6, em.PanicError),
        (7, em.UnknownError),
    ],
)
def test_error_class_per_kind(status: int, cls: type) -> None:
    """Given each C status kind, when checked, then its error class is raised with the kind."""
    from ricemath_elliptic_modular import _errors

    with pytest.raises(cls) as caught:
        _errors.check(status, _native.ErrorDetail())
    assert type(caught.value) is cls
    assert caught.value.kind == status
    assert caught.value.position is None


def test_shared_fresh_input_python_equals_c() -> None:
    """Given a fresh input, when calling Python and C, then the bits are equal."""
    out, detail = ct.c_double(), _native.ErrorDetail()
    assert _native.LIB.rm_elliptic_ellipk(0.123456789, ct.byref(out), ct.byref(detail)) == 0
    assert struct.pack("<d", em.ellipk(0.123456789)) == struct.pack("<d", out.value)
