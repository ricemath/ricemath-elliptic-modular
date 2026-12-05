"""Compare concurrent fixture calls with their serial results."""

from concurrent.futures import ThreadPoolExecutor
from time import monotonic

import ricemath_elliptic_modular as em
from test_replay import FUNCTIONS, Row, arguments, read_results, result_bits


def outcome(row: Row) -> tuple:
    """Capture exact result words or the complete identifying error triple."""
    function = FUNCTIONS[row.function][0]
    if row.precision == "f32":
        function = getattr(em, function.__name__ + "_f32")
    try:
        return (result_bits(function(*arguments(row))),)
    except em.EllipticModularError as error:
        return type(error), error.status, error.name


def test_threads_equal_serial_bits() -> None:
    """Given eight workers, when replaying four times, then serial bits and errors agree."""
    started = monotonic()
    rows, count = read_results()
    assert count > 0
    assert {(r.precision, r.function) for r in rows} == {
        (precision, name) for precision in ("f64", "f32") for name in FUNCTIONS
    }
    serial = [outcome(row) for row in rows]
    # The C library has no state; each call makes its own detail struct.
    # ctypes.CDLL releases the interpreter lock during each native call.
    with ThreadPoolExecutor(max_workers=8) as executor:
        for index, actual in enumerate(executor.map(outcome, rows * 4)):
            row = rows[index % count]
            assert actual == serial[index % count], (
                f"{row.precision} {row.function} {row.case}: {actual}"
            )
    assert monotonic() - started < 20, "thread replay must finish within 20 s"
