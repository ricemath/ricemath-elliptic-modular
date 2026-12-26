"""Uncertain numbers through the same function names; no network, no extra package."""

import math
import types
import warnings
from itertools import starmap
from pathlib import Path
from typing import Any, cast

import pyrmathellipticmodular as em
import pytest

REFERENCE = Path(__file__).resolve().parents[2] / "tests/data/uncertain_reference.tsv"
STD_DEVS = (0.002, 0.004, 0.006, 0.008)


class Meas:
    """A small linear uncertain number: nominal value and coefficients over unit sources."""

    _next = 0

    def __init__(self, nominal: float, std_dev: float = 0.0, terms: dict | None = None) -> None:
        """Make a number from a nominal value and a standard deviation."""
        self.nominal = nominal
        if terms is None:
            Meas._next += 1
            terms = {Meas._next: std_dev} if std_dev else {}
        self.terms = terms

    @property
    def std_dev(self) -> float:
        """Return the standard deviation of the linear terms."""
        return math.sqrt(sum(c * c for c in self.terms.values()))

    def _lin(self, other: "Meas | float", sign: float) -> "Meas":
        o = other if isinstance(other, Meas) else Meas(other)
        terms = self.terms.copy()
        for key, c in o.terms.items():
            terms[key] = terms.get(key, 0.0) + sign * c
        return Meas(self.nominal + sign * o.nominal, terms=terms)

    def __add__(self, other: "Meas | float") -> "Meas":
        """Operator with linear propagation."""
        return self._lin(other, 1.0)

    __radd__ = __add__

    def __sub__(self, other: "Meas | float") -> "Meas":
        """Operator with linear propagation."""
        return self._lin(other, -1.0)

    def __rsub__(self, other: float) -> "Meas":
        """Operator with linear propagation."""
        return Meas(other)._lin(self, -1.0)

    def __mul__(self, k: float) -> "Meas":
        """Operator with linear propagation."""
        return Meas(self.nominal * k, terms={i: c * k for i, c in self.terms.items()})

    __rmul__ = __mul__


def _rows() -> list[tuple[str, list[float], list[float]]]:
    rows = []
    for line in REFERENCE.read_text().splitlines():
        if not line or line.startswith(("#", "jacobi_")):
            continue
        cols = line.split("\t")
        args = [float(c) for c in cols[1:5] if c != "-"]
        grads = [float(c) for c in cols[5:9] if c != "-"]
        rows.append((cols[0], args, grads))
    return rows


@pytest.mark.filterwarnings("ignore::pyrmathellipticmodular.NearLimitWarning")
def test_reference_rows_replay_in_python() -> None:
    """Reference rows replay in python."""
    rows = _rows()
    assert len(rows) >= 40
    for name, args, grads in rows:
        func = getattr(em, name)
        got = func(*starmap(Meas, zip(args, STD_DEVS, strict=False)))
        want = math.sqrt(sum((g * s) ** 2 for g, s in zip(grads, STD_DEVS, strict=False)))
        assert got.nominal.hex() == func(*args).hex(), name
        assert abs(got.std_dev - want) <= 1e-9 * want, (name, got.std_dev, want)


def test_plain_calls_are_unchanged() -> None:
    """Plain calls are unchanged."""
    assert em.ellipk(0.5) == pytest.approx(1.8540746773013717, rel=1e-15)
    assert isinstance(em.ellipk(0.5), float)
    assert isinstance(em.jacobi_sn_cn_dn(0.3, 0.5), em.SnCnDn)
    with pytest.raises(TypeError):
        em.ellipk("a")  # type: ignore[arg-type]
    with pytest.raises(em.EllipticModularError):
        em.ellipk(2.0)


def test_mixed_plain_and_uncertain_arguments_and_keywords() -> None:
    """Mixed plain and uncertain arguments and keywords."""
    r = em.jacobi_sn(0.3, m=Meas(0.5, 0.01))
    assert r.nominal.hex() == em.jacobi_sn(0.3, 0.5).hex()
    assert r.std_dev > 0


def test_same_input_in_two_calls_keeps_the_correlation() -> None:
    """Same input in two calls keeps the correlation."""
    x = Meas(0.4, 0.01)
    assert (em.ellipk(x) - em.ellipk(x)).std_dev == 0.0
    y = Meas(0.4, 0.01)
    assert (em.ellipk(x) - em.ellipk(y)).std_dev > 0.0


def test_same_input_twice_in_one_call_is_fully_correlated() -> None:
    """Same input twice in one call is fully correlated."""
    x = Meas(0.4, 0.01)
    both = em.carlson_rf(x, x, 1.0)
    apart = em.carlson_rf(x, Meas(0.4, 0.01), 1.0)
    assert both.std_dev != pytest.approx(apart.std_dev)


def test_exact_inputs_give_zero_std_dev() -> None:
    """Exact inputs give zero std dev."""
    assert em.ellipk(Meas(0.4, 0.0)).std_dev == 0.0


def test_near_limit_warning_names_the_input() -> None:
    """Near limit warning names the input."""
    with pytest.warns(em.NearLimitWarning, match="input m") as seen:
        r = em.ellipk(Meas(0.99, 0.01))
    assert issubclass(em.NearLimitWarning, UserWarning)
    assert len(seen) == 1
    assert r.nominal == em.ellipk(0.99)


def test_no_warning_far_from_the_limit() -> None:
    """No warning far from the limit."""
    with warnings.catch_warnings():
        warnings.simplefilter("error")
        em.ellipk(Meas(0.2, 0.01))


@pytest.mark.parametrize("bad", [-0.1, math.inf, math.nan])
def test_bad_std_dev_names_std_dev(bad: float) -> None:
    """Bad std dev names std dev."""
    x: Any = types.SimpleNamespace(nominal=0.4, std_dev=bad)
    with pytest.raises(em.BadStdDevError, match="std_dev"):
        em.ellipk(x)


def test_nominal_outside_the_range_is_the_plain_error() -> None:
    """Nominal outside the range is the plain error."""
    with pytest.raises(em.EllipticModularError):
        em.ellipk(Meas(2.0, 0.01))


def test_object_without_the_attributes_keeps_the_plain_error() -> None:
    """Object without the attributes keeps the plain error."""
    with pytest.raises(TypeError):
        em.ellipk(object())  # type: ignore[arg-type]


def test_multi_output_result_has_an_uncertain_value_in_each_field() -> None:
    """Multi output result has an uncertain value in each field."""
    r: Any = em.jacobi_sn_cn_dn(Meas(0.3, 0.01), Meas(0.5, 0.01))
    assert isinstance(r, em.SnCnDnUncertain)
    assert r.unavailable == {}
    assert "unavailable" in repr(r)
    assert all(cast("Any", f).std_dev > 0 for f in (r.sn, r.cn, r.dn))
