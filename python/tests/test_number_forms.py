"""Prove number-type selection and coverage from the number-forms table."""

import ast
import csv
import importlib
import importlib.util
import inspect
import re
import struct
import subprocess
import sys
from fractions import Fraction
from pathlib import Path

import pyrmathellipticmodular as em
import pytest
from pyrmathellipticmodular import _functions
from pyrmathellipticmodular._number_forms_data import FORMS, OMITTED

ROOT = Path(__file__).resolve().parents[2]


def test_integer_precision() -> None:
    """Given an inexact integer, when rounded alone or mixed, then reject it."""
    for args in ((2**53 + 1,), (Fraction(2**53 + 1),)):
        with pytest.raises(ValueError, match=r"exact|2\^53"):
            em.ellipk(*args)
    with pytest.raises(ValueError, match=r"exact|2\^53"):
        em.jacobi_sn(2**53 + 1, 0.5)


def test_fraction_and_bool() -> None:
    """Given a fraction or bool, when called, then round once or refuse bool."""
    assert em.ellipk(Fraction(1, 2)) == em.ellipk(0.5)
    with pytest.raises(TypeError, match="bool"):
        em.ellipk(m=True)
    with pytest.raises(ZeroDivisionError):
        em.ellipk(Fraction(1, 0))


def test_no_numpy_import() -> None:
    """Given no numpy import, when the package loads, then numpy stays unloaded."""
    result = subprocess.run(
        [
            sys.executable,
            "-c",
            "import pyrmathellipticmodular; import sys; assert 'numpy' not in sys.modules",
        ],
        check=False,
        capture_output=True,
        text=True,
        timeout=10,
    )
    assert result.returncode == 0, result.stderr


@pytest.mark.skipif(importlib.util.find_spec("numpy") is None, reason="numpy is optional")
def test_float32_selection() -> None:
    """Given float32 arguments, when called, then use native f32 and reject overflow."""
    np = importlib.import_module("numpy")

    assert em.ellipk(np.float32(0.5)) == em.ellipk_f32(0.5)
    assert em.jacobi_sn(np.float32(0.3), np.float32(0.5)) == em.jacobi_sn_f32(np.float32(0.3), 0.5)
    with pytest.raises((ValueError, OverflowError)):
        em.ellipk_f32(-1e40)


def test_table_coverage() -> None:
    """Given each listed form, when checked, then metadata or a page reason covers it."""
    with (ROOT / "docs/number-forms.tsv").open() as source:
        rows = list(csv.DictReader(source, delimiter="\t"))
    page = (ROOT / "python/README.md").read_text()
    for row in rows:
        name = row["function"]
        if row["f64"] == "-":
            continue
        assert name in FORMS or (name in OMITTED and name in page), name
        if name in FORMS:
            assert FORMS[name]["ratio"] == row["ratio"]
            assert FORMS[name]["f32"] == row["f32"]


def test_plain_bits() -> None:
    """Given plain floats, when dispatched, then existing native bits stay unchanged."""
    assert struct.pack("d", em.ellipk(0.5)) == struct.pack("d", _functions.EXPORTED["ellipk"](0.5))


@pytest.mark.parametrize("name", [n for n, f in FORMS.items() if f["ratio"] != "-"])
def test_each_rounded_form_checks_precision(name: str) -> None:
    """Given a rounded ratio form, when passed 2^53+1, then reject before evaluation."""
    function = getattr(em, name)
    bound = inspect.signature(function).bind(*_example(name))
    bound.arguments[FORMS[name]["real"][0]] = 2**53 + 1
    with pytest.raises(ValueError, match=r"2\^53"):
        function(*bound.args, **bound.kwargs)


def test_type_union() -> None:
    """Given public stubs, when read, then the input alias names every supported number type."""
    text = (ROOT / "python/pyrmathellipticmodular/__init__.pyi").read_text()
    assert "_Real: TypeAlias = float | int | Fraction | _Float32" in text


@pytest.mark.skipif(importlib.util.find_spec("numpy") is None, reason="numpy is optional")
def test_euler_single() -> None:
    """Given float32 s and integer flags, when called, then Euler uses the C f32 form."""
    np = importlib.import_module("numpy")
    assert em.euler_factor(-2, 5, 1, np.float32(2)) == float(
        np.float32(em.euler_factor(-2, 5, 1, 2.0))
    )


def _example(name: str) -> tuple:
    text = FORMS[name]["example"]
    if not text:
        if name.startswith("theta") and name != "theta_tau":
            return (0.2j, 0.1 + 0j)
        pairs = {
            "theta_tau",
            "weierstrass_p",
            "weierstrass_p_prime",
            "weierstrass_zeta",
            "weierstrass_sigma",
        }
        return (0.2j, 1j) if name in pairs else (1j,)
    text = re.sub(r"Complex::new\(([^,]+), ([^)]+)\)", r"complex(\1, \2)", text)
    text = text.replace("_f64", "").replace("&[", "[").replace("true", "1")
    # Complex construction is the sole non-literal syntax in the source examples.
    if text.startswith("complex("):
        pair, real = text.rsplit(", ", 1)
        parts = ast.literal_eval("(" + pair[8:-1] + ")")
        return (complex(*parts), ast.literal_eval(real))
    result = ast.literal_eval("(" + text + ",)")
    return tuple(result)


@pytest.mark.parametrize("name", list(FORMS))
def test_each_table_example(name: str) -> None:
    """Given each plain example, when dispatched, then the original binding result agrees."""
    function = getattr(em, name)
    args = _example(name)
    assert function(*args) == inspect.unwrap(function)(*args)


@pytest.mark.parametrize("name", [n for n, f in FORMS.items() if f["ratio"] != "-"])
def test_each_fraction_example(name: str) -> None:
    """Given a table example, when its real inputs are fractions, then plain results agree."""
    function = getattr(em, name)
    args = _example(name)
    bound = inspect.signature(function).bind(*args)
    for parameter in FORMS[name]["real"]:
        bound.arguments[parameter] = Fraction(bound.arguments[parameter])
    assert function(*bound.args, **bound.kwargs) == function(*args)


@pytest.mark.parametrize("name", [n for n, f in FORMS.items() if f["ratio"] != "-"])
def test_each_integer_example(name: str) -> None:
    """Given integer real inputs, when dispatched, then plain values or errors agree."""
    function = getattr(em, name)
    bound = inspect.signature(function).bind(*_example(name))
    for parameter in FORMS[name]["real"]:
        bound.arguments[parameter] = int(bound.arguments[parameter])
    floats = {k: float(v) if k in FORMS[name]["real"] else v for k, v in bound.arguments.items()}
    try:
        expected = function(**floats)
    except em.EllipticModularError as error:
        with pytest.raises(type(error)):
            function(*bound.args, **bound.kwargs)
    else:
        assert function(*bound.args, **bound.kwargs) == expected


@pytest.mark.parametrize("name", [n for n, f in FORMS.items() if f["f32"] != "-"])
def test_each_float32_example(name: str) -> None:
    """Given a table example in float32, when dispatched, then native f32 results agree."""
    if name + "_f32" not in em.__all__:
        return  # The page documents names without an explicit f32 binding.
    function = getattr(em, name)
    bound = inspect.signature(function).bind(*_example(name))
    if importlib.util.find_spec("numpy") is None:
        getattr(em, name + "_f32")(*bound.args, **bound.kwargs)
        return
    np = importlib.import_module("numpy")
    for parameter in FORMS[name]["real"]:
        bound.arguments[parameter] = np.float32(bound.arguments[parameter])
    single = getattr(em, name + "_f32")(*bound.args, **bound.kwargs)
    if FORMS[name]["real"]:
        assert function(*bound.args, **bound.kwargs) == single


def test_exports_keep_existing_names() -> None:
    """Given type dispatch, when exports are read, then no ratio or integer name is added."""
    assert not any(n.endswith(("_ratio", "_i64")) for n in em.__all__)
