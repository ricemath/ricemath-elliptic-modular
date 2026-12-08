"""Scenarios of features/pyo3_functions.feature (one test per scenario, named after it).

The ctypes layer has no slice function, so the pyo3 module has none either: these tests check
that a buffer argument (bytes, array.array, memoryview) gets the same result or error class in
both layers, for the f64 and the f32 form of every function. pytest-bdd is not installed on the
gate host, so each scenario is a plain pytest test.
"""

import array
import inspect

from pyrmathellipticmodular import _functions
from test_bdd_pyo3_package import load_native_pyo3
from test_bdd_pyo3_parity import outcome


def compare(buffers: list[object]) -> None:
    """Each function gets each buffer in each position: both layers give the same outcome."""
    native = load_native_pyo3()
    for name, function in _functions.EXPORTED.items():
        ours = getattr(native, name)
        count = len(inspect.signature(function).parameters)
        for buffer in buffers:
            for position in range(count):
                args: list[object] = [0.25] * count
                args[position] = buffer
                assert outcome(ours, *args) == outcome(function, *args), (name, buffer, position)


def test_buffer_protocol_inputs() -> None:
    """Given f64 and f32 buffers, when a function gets one, then both layers agree."""
    native = load_native_pyo3()
    f64 = array.array("d", [0.25, 0.5])
    f32 = array.array("f", [0.25, 0.5])
    compare([f64.tobytes(), f32.tobytes(), f64, f32, memoryview(f64), memoryview(f32)])
    # Neither layer has a slice function: a buffer is no valid argument.
    assert outcome(native.ellipk, f64) == outcome(_functions.EXPORTED["ellipk"], f64) == "TypeError"
    # A scalar read from the buffer gives the same value in both layers.
    for suffix, values in (("", f64), ("_f32", f32)):
        for value in memoryview(values):
            ours = getattr(native, "ellipk" + suffix)(value)
            assert ours == _functions.EXPORTED["ellipk" + suffix](value)


def test_slice_edge_cases() -> None:
    """Given empty, non-contiguous and wrong-type buffers, then both layers agree."""
    data = array.array("d", [0.25, 0.5, 0.75, 1.0])
    compare(
        [
            b"",
            array.array("d"),
            memoryview(b""),
            memoryview(data)[::2],
            array.array("i", [1, 2]),
            memoryview(b"\x00" * 8).cast("B"),
            bytearray(8),
        ]
    )
