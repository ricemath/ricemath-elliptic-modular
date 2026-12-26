"""Replay every native fixture result through the public package, the ctypes layer and pyo3."""

import importlib
import os
import re
import struct
from collections.abc import Callable
from dataclasses import dataclass, fields, is_dataclass
from pathlib import Path
from types import ModuleType, SimpleNamespace

import pyrmathellipticmodular as em
import pytest

RESULTS_VARIABLE = "RICEMATH_ELLIPTIC_MODULAR_RESULTS"
ERROR_CLASS_NAME = "EllipticModularError"
PYO3_DIR_VARIABLE = "RICEMATH_ELLIPTIC_MODULAR_PYO3_DIR"
# "wheel": the installed package must already use its compiled _native_pyo3 module.
REQUIRE_PYO3_VARIABLE = "RICEMATH_ELLIPTIC_MODULAR_REQUIRE_PYO3"
ROOT = Path(__file__).resolve().parents[2]
# Order is the stable dispatch numbering in wasm/src/lib.rs. Each entry gives
# the function, complex-pair starting slots, and integer argument slots.
_FUNCTION_ROWS = """
ellipk:-;ellipe:-;nome:-;parameter_from_nome:-;
jacobi_sn:-;jacobi_cn:-;jacobi_dn:-;jacobi_am:-;jacobi_sn_cn_dn:-;
jacobi_sn_complex:0;jacobi_cn_complex:0;jacobi_dn_complex:0;jacobi_sn_cn_dn_complex:0;
theta1:0,2;theta2:0,2;theta3:0,2;theta4:0,2;dedekind_eta:0;
eisenstein_e4:0;eisenstein_e6:0;modular_discriminant:0;klein_j:0;
weierstrass_g2:0;weierstrass_g3:0;weierstrass_p:0,2;weierstrass_p_prime:0,2;
reduce_tau:0;automorphy_factor:-;
carlson_rf:-;carlson_rd:-;carlson_rc:-;ellipf:-;ellipe_incomplete:-;
carlson_rj:-;carlson_rg:-;ellippi:-;ellippi_incomplete:-;
jacobi_sn_cn_dn_any_m:-;jacobi_sn_any_m:-;jacobi_cn_any_m:-;jacobi_dn_any_m:-;
jacobi_arcsn:-;jacobi_arccn:-;jacobi_arcdn:-;jacobi_epsilon:-;jacobi_zeta:-;
eisenstein_e2:0;theta1_prime:0,2;theta2_prime:0,2;theta3_prime:0,2;theta4_prime:0,2;
theta_tau:0,2;weierstrass_zeta:0,2;weierstrass_sigma:0,2;
"""
# The curve functions follow the others in the WebAssembly list. The Python package does not
# replay them here; the wasm tests (wasm/tests/curve.mjs) do.
_CURVE_NAMES = (
    "curve_discriminant",
    "curve_j_invariant",
    "curve_j_invariant_fraction",
    "curve_is_on_curve",
    "curve_neg",
    "curve_add",
    "curve_double",
    "curve_scalar_mul",
    "curve_point_count",
    "curve_point_count_legendre",
    "curve_point_count_bsgs",
    "curve_point_count_work_len",
    "curve_is_prime",
    "frobenius_trace",
    "sato_tate_angle",
    "euler_factor",
    "l_coefficients",
    "l_series",
    "l_value_at_1",
)
FUNCTION_NAMES = (
    tuple(entry.strip().split(":")[0] for entry in _FUNCTION_ROWS.split(";") if entry.strip())
    + tuple(_CURVE_NAMES)
)
# No current fixture-backed function takes an integer input. Keep integer slots
# explicit so the same decoder can be used by concurrent-call replay tests.
FUNCTIONS: dict[str, tuple[Callable, tuple[int, ...], tuple[int, ...]]] = {
    name: (getattr(em, name), tuple(map(int, pairs.split(","))) if pairs != "-" else (), ())
    for entry in _FUNCTION_ROWS.split(";")
    if entry.strip()
    for name, pairs in (entry.strip().split(":"),)
    if name != "automorphy_factor"
}


@dataclass(frozen=True)
class Row:
    """One native call, with f32 results already widened to f64 by Rust."""

    precision: str
    function: str
    case: str
    arguments: tuple[float, ...]
    result_bits: tuple[str, ...]
    status: int
    field: str


def decode_bits(text: str) -> float:
    """Decode exactly one hexadecimal f64 word, preserving signed zero."""
    assert re.fullmatch(r"[0-9a-f]{16}", text), f"invalid f64 bits: {text!r}"
    return struct.unpack(">d", bytes.fromhex(text))[0]


def decode_line(line: str) -> Row:
    """Decode one R line, retaining expected results as exact hexadecimal words."""
    columns = line.split("\t")
    assert len(columns) == 8, f"expected eight columns: {line!r}"
    tag, precision, number, case, inputs, outputs, status, field = columns
    assert tag == "R", f"invalid row tag: {tag!r}"
    assert precision in {"f32", "f64"}, f"invalid precision: {precision!r}"
    assert re.fullmatch(r"0|[1-9][0-9]*", number), f"invalid function number: {number!r}"
    assert int(number) < len(FUNCTION_NAMES), f"unknown function number: {number}"
    assert re.fullmatch(r"0|[1-9][0-9]*", status), f"invalid status: {status!r}"
    arguments = () if inputs == "-" else tuple(decode_bits(v) for v in inputs.split(","))
    result_bits = () if outputs == "-" else tuple(outputs.split(","))
    for bits in result_bits:
        decode_bits(bits)
    return Row(
        precision, FUNCTION_NAMES[int(number)], case, arguments, result_bits, int(status), field
    )


def read_results() -> tuple[list[Row], int]:
    """Read the required result stream and validate its terminal count record."""
    filename = os.environ.get(RESULTS_VARIABLE)
    assert filename, f"{RESULTS_VARIABLE} must name the native fixture result file"
    lines = Path(filename).read_text(encoding="utf-8").splitlines()
    assert lines, "empty result stream: missing END count"
    assert re.fullmatch(r"END [0-9]+", lines[-1]), "missing terminal END count"
    rows = [decode_line(line) for line in lines[:-1]]
    count = int(lines[-1][4:])
    assert len(rows) == count, "R count differs from END count"
    return rows, count


def arguments(row: Row) -> list[complex | float | int]:
    """Rebuild complex and integer inputs according to the dispatch table."""
    _, complex_slots, integer_slots = FUNCTIONS[row.function]
    values: list[complex | float | int] = []
    slot = 0
    while slot < len(row.arguments):
        value = row.arguments[slot]
        if slot in complex_slots:
            values.append(complex(value, row.arguments[slot + 1]))
            slot += 2
        else:
            values.append(int(value) if slot in integer_slots else value)
            slot += 1
    return values


def result_bits(value: object) -> tuple[str, ...]:
    """Flatten public records in field order and encode widened results as f64."""
    if is_dataclass(value) and not isinstance(value, type):
        return tuple(
            bit for field in fields(value) for bit in result_bits(getattr(value, field.name))
        )
    if isinstance(value, complex):
        return result_bits(value.real) + result_bits(value.imag)
    assert isinstance(value, (int, float)), f"unexpected result type: {type(value)}"
    return (struct.pack(">d", value).hex(),)


def ctypes_backend() -> SimpleNamespace:
    """Return the ctypes layer over the C library, whichever backend the package uses."""
    functions = importlib.import_module("pyrmathellipticmodular._functions")
    errors = importlib.import_module("pyrmathellipticmodular._errors")
    return SimpleNamespace(**functions.EXPORTED, EllipticModularError=errors.EllipticModularError)


def pyo3_backend() -> ModuleType:
    """Return the compiled module: the package's own, or the gate build from its folder."""
    backend = getattr(em, "_backend", None)
    if backend is not None:
        return backend
    if os.environ.get(REQUIRE_PYO3_VARIABLE):
        pytest.fail("the installed package does not use pyrmathellipticmodular._native_pyo3")
    folder = os.environ.get(PYO3_DIR_VARIABLE)
    if not folder:
        pytest.skip(f"{PYO3_DIR_VARIABLE} is not set (tools/gate.sh sets it)")
    if folder not in em.__path__:
        em.__path__.append(folder)
    return importlib.import_module("pyrmathellipticmodular._native_pyo3")


BACKENDS: dict[str, Callable[[], object]] = {
    "package": lambda: em,
    "ctypes": ctypes_backend,
    "pyo3": pyo3_backend,
}


def replay_call(row: Row, backend: object = em) -> tuple[int, tuple[str, ...], str]:
    """Call the precision twin of one backend and return status, bits, and error field."""
    suffix = "_f32" if row.precision == "f32" else ""
    function = getattr(backend, row.function + suffix)
    error_class = getattr(backend, ERROR_CLASS_NAME)
    try:
        value = function(*arguments(row))
    except error_class as error:
        return error.status, (), error.name or "-"
    return 0, result_bits(value), "-"


def compare_call(row: Row, backend: object = em) -> str | None:
    """Return a diagnostic for a differing call, or None for an exact match."""
    expected = (row.status, row.result_bits, row.field)
    actual = replay_call(row, backend)
    if actual != expected:
        return f"{row.precision} {row.function} {row.case}: expected {expected}, got {actual}"
    return None


@pytest.mark.parametrize("name", list(BACKENDS))
def test_fixture_rows_replay(name: str) -> None:
    """Given Rust rows, when replayed through each backend, then bits and errors agree."""
    backend = BACKENDS[name]()
    rows, count = read_results()
    assert len(rows) == count, "R count differs from END count"
    differences = [
        difference for row in rows if (difference := compare_call(row, backend)) is not None
    ]
    assert not differences, f"{len(differences)} fixture differences:\n" + "\n".join(
        differences[:10]
    )


def test_pyo3_replay_covers_both_precisions() -> None:
    """Given the fixtures, when replayed through _native_pyo3, then f64 and f32 rows pass."""
    backend = pyo3_backend()
    assert backend.__name__ == "pyrmathellipticmodular._native_pyo3"
    rows, _ = read_results()
    for precision in ("f64", "f32"):
        chosen = [row for row in rows if row.precision == precision]
        assert chosen, f"no {precision} rows"
        assert all(compare_call(row, backend) is None for row in chosen), precision


def test_every_function_covered() -> None:
    """Given a complete stream, when inspected, then every function and END count agree."""
    rows, count = read_results()
    native = (ROOT / "wasm/src/lib.rs").read_text(encoding="utf-8").split("/// Why")[0]
    assert tuple(re.findall(r'c"(\w+)"', native)) == FUNCTION_NAMES
    assert len(rows) == count, "R count differs from END count"
    assert rows, "no R rows"
    seen = {(row.precision, row.function) for row in rows}
    expected = {(precision, name) for precision in ("f64", "f32") for name in FUNCTIONS}
    assert seen == expected, f"missing {expected - seen}; unexpected {seen - expected}"


def test_missing_results_variable(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given no result path, when loading the replay, then failure names the variable."""
    monkeypatch.delenv(RESULTS_VARIABLE, raising=False)
    with pytest.raises(AssertionError, match=RESULTS_VARIABLE):
        read_results()


def test_mismatched_end_count(monkeypatch: pytest.MonkeyPatch, tmp_path: Path) -> None:
    """Given a wrong END count, when decoding for reuse, then reject the stream."""
    records = Path(os.environ[RESULTS_VARIABLE]).read_text(encoding="utf-8").splitlines()
    records[-1] = f"END {len(records)}"
    filename = tmp_path / "wrong-count.tsv"
    filename.write_text("\n".join(records) + "\n", encoding="utf-8")
    monkeypatch.setenv(RESULTS_VARIABLE, str(filename))
    with pytest.raises(AssertionError, match="R count differs from END count"):
        read_results()
