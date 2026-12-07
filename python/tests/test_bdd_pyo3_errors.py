"""Scenarios of features/pyo3_errors.feature (one test per scenario, named after it).

pytest-bdd is not installed on the gate host and the gate is offline, so each scenario is a plain
pytest test; test_every_scenario_has_a_test keeps the feature file and the tests in step.
"""

import pathlib

import pytest
from test_bdd_pyo3_package import load_native_pyo3, scenario_tests

import pyrmellipticmodular
from pyrmellipticmodular import _errors
from pyrmellipticmodular._native import ErrorDetail

FEATURE = pathlib.Path(__file__).parent / "features" / "pyo3_errors.feature"
FIELDS = ("expected", "found", "index", "expected_value", "found_value")
# Every kind, with no position and with the positions 0 and 1.
STATUSES = [kind + 256 * position for kind in range(1, 8) for position in range(3)]


def chain(cls: type) -> list[str]:
    return [base.__name__ for base in cls.__mro__]


def state(error: BaseException) -> tuple:
    return type(error).__name__, str(error), error.args, sorted(vars(error).items())


def ctypes_error(code: int, field: str, reason: str, set_bits: int = 0) -> BaseException:
    detail = ErrorDetail(code=code, set=set_bits, field=field.encode(), reason=reason.encode())
    for number, name in enumerate(FIELDS):
        setattr(detail, name, number + 1)
    with pytest.raises(_errors.EllipticModularError) as raised:
        _errors.check(code, detail)
    return raised.value


def test_every_scenario_has_a_test():
    names = scenario_tests(FEATURE)
    assert len(names) == 2
    for name in names:
        assert callable(globals().get(name)), f"no test for scenario {name}"


def test_error_classes_match_the_ctypes_layer():
    native = load_native_pyo3()
    assert [c.__name__ for c in native.ERRORS] == [c.__name__ for c in _errors.ERRORS]
    classes = (_errors.EllipticModularError, *_errors.ERRORS)
    for ours, theirs in zip((native.EllipticModularError, *native.ERRORS), classes, strict=True):
        assert getattr(native, theirs.__name__) is ours
        assert chain(ours) == chain(theirs)
    # The status number of a class is its kind: ERRORS[kind - 1].
    assert [(k.name, k.value) for k in native.Kind] == [(k.name, k.value) for k in _errors.Kind]
    for status in STATUSES:
        assert native.error_kind_name(status) == _errors.LIB.rm_elliptic_error_kind_name(status).decode()
    for set_bits in (0, 1, 5, 31):
        for status in STATUSES:
            detail = native.ErrorDetail(status, b"m", b"why")
            detail.set = set_bits
            for number, name in enumerate(FIELDS):
                setattr(detail, name, number + 1)
            ours = native.ERRORS[(status & 255) - 1](status, detail)
            assert state(ours) == state(ctypes_error(status, "m", "why", set_bits))
            assert ours.status == status
            assert int(ours.kind) == status & 255


def test_each_status_maps_to_the_same_class():
    native = load_native_pyo3()
    for status in STATUSES:
        with pytest.raises(native.EllipticModularError) as raised:
            native._raise_status(status, "m", "a reason")
        assert state(raised.value) == state(ctypes_error(status, "m", "a reason"))
    # Each Rust error variant gives the C status of capi (kind, position of m in (m, out)).
    for kind, variant in enumerate(("invalid_input", "unsupported", "no_value", "no_convergence"), 1):
        status, field = (kind + 256, "m") if kind <= 2 else (kind, "")
        with pytest.raises(native.EllipticModularError) as raised:
            native._raise_rust_error(variant)
        assert state(raised.value) == state(ctypes_error(status, field, "test reason"))
    # A real Rust error of a function equals the error of the C library through ctypes.
    for m in (2.0, float("nan"), float("inf")):
        with pytest.raises(_errors.EllipticModularError) as theirs:
            pyrmellipticmodular.ellipk(m)
        with pytest.raises(native.EllipticModularError) as ours:
            native.ellipk(m)
        assert state(ours.value) == state(theirs.value)
