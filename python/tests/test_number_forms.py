"""Prove number-type selection and coverage from the number-forms table."""

import csv
import importlib.util
import struct
import subprocess
import sys
from fractions import Fraction
from pathlib import Path

import pyrmathellipticmodular as em
import pytest

ROOT = Path(__file__).resolve().parents[2]


def test_integer_precision() -> None:
    """Given an inexact integer, when rounded alone or mixed, then reject it."""
    for args in [(2**53 + 1,), (Fraction(2**53 + 1),)]:
        with pytest.raises(ValueError, match="exact|2\\^53"):
            em.ellipk(*args)
    with pytest.raises(ValueError, match="exact|2\\^53"):
        em.jacobi_sn(2**53 + 1, 0.5)


def test_fraction_and_bool() -> None:
    """Given a fraction or bool, when called, then round once or refuse bool."""
    assert em.ellipk(Fraction(1, 2)) == em.ellipk(0.5)
    with pytest.raises(TypeError, match="bool"):
        em.ellipk(True)
    with pytest.raises(ZeroDivisionError):
        em.ellipk(Fraction(1, 0))


def test_no_numpy_import() -> None:
    """Given no numpy import, when the package loads, then numpy stays unloaded."""
    result = subprocess.run(
        [sys.executable, "-c", "import pyrmathellipticmodular; import sys; assert 'numpy' not in sys.modules"],
        check=False, capture_output=True, text=True, timeout=10,
    )
    assert result.returncode == 0, result.stderr


@pytest.mark.skipif(importlib.util.find_spec("numpy") is None, reason="numpy is optional")
def test_float32_selection() -> None:
    """Given float32 arguments, when called, then use native f32 and reject overflow."""
    import numpy as np

    assert em.ellipk(np.float32(0.5)) == em.ellipk_f32(0.5)
    assert em.jacobi_sn(np.float32(0.3), np.float32(0.5)) == em.jacobi_sn_f32(np.float32(0.3), 0.5)
    with pytest.raises((ValueError, OverflowError)):
        em.ellipk_f32(-1e40)


def test_table_coverage() -> None:
    """Given each listed form, when checked, then metadata or a page reason covers it."""
    from pyrmathellipticmodular._number_forms_data import FORMS, OMITTED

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
    from pyrmathellipticmodular import _functions

    assert struct.pack("d", em.ellipk(0.5)) == struct.pack("d", _functions.ellipk(0.5))
