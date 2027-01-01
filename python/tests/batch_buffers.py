"""Standalone standard-library checks of the double-buffer table interface."""

import ctypes as ct
import importlib
import math
import os
import struct
from array import array
from collections.abc import Callable

import pyrmathellipticmodular as em

NAMES = ("ellipk", "ellipe", "nome", "parameter_from_nome")


def _failure(
    error: type[Exception], batch: Callable[[object, object], None], source: object, output: object
) -> Exception:
    try:
        batch(source, output)
    except error as failure:
        return failure
    message = "expected batch failure"
    raise AssertionError(message)


def test_scalar_bits_and_bad_elements() -> None:
    """Compare scalar bits at every specified length and isolate each bad element."""
    for name in NAMES:
        scalar, batch = getattr(em, name), getattr(em, name + "_batch")
        for length in (0, 1, 63, 64, 65, 200):
            source = array("d", (i % 16 / 16 for i in range(length)))
            output = array("d", [-7.0]) * length
            batch(memoryview(source).toreadonly(), output)
            expected = array("d", (scalar(x) for x in source))
            assert output.tobytes() == expected.tobytes()
            for bad in (math.nan, math.inf, 2.0) if length else ():
                index = length // 2
                saved = source[index]
                source[index] = bad
                raised = _failure(em.InvalidInputError, batch, source, output)
                assert getattr(raised, "index", None) == index
                assert math.isnan(output[index])
                for i, x in enumerate(source):
                    if i != index:
                        assert struct.pack("d", output[i]) == struct.pack("d", scalar(x))
                source[index] = saved


def test_lengths_buffers_and_aliases() -> None:
    """Reject malformed buffers before writes and support strided aliases."""
    for name in NAMES:
        scalar, batch = getattr(em, name), getattr(em, name + "_batch")
        for n, m in ((0, 1), (1, 0), (63, 64), (65, 64), (200, 201)):
            output = array("d", [-7.0]) * m
            _failure(ValueError, batch, array("d", [0.25]) * n, output)
            assert output.tolist() == [-7.0] * m
        for bad in (array("f", [0.25]), [0.25], b"bad"):
            _failure(TypeError, batch, bad, array("d", [0.0]))
        _failure(TypeError, batch, array("d", [0.25]), memoryview(array("d", [0.0])).toreadonly())
        c_source = (ct.c_double * 2)(0.25, 0.5)
        c_output = (ct.c_double * 2)()
        batch(c_source, c_output)
        batch(memoryview(c_source)[::2], memoryview(c_output)[::2])
        assert bytes(c_output) == array("d", (scalar(x) for x in c_source)).tobytes()
        source = array("d", [0.0, -7.0, 0.25, -7.0, 0.5, -7.0])
        expected = array("d", (scalar(x) for x in source[::2]))
        batch(memoryview(source)[::2], memoryview(source)[::2])
        assert source[::2].tobytes() == expected.tobytes()
        assert source[1::2].tolist() == [-7.0] * 3
        output = array("d", [0.0]) * 4
        raised = _failure(
            em.InvalidInputError, batch, array("d", [0.25, math.nan, 2.0, 0.5]), output
        )
        assert getattr(raised, "index", None) == 1
        assert math.isnan(output[1])
        assert math.isnan(output[2])
        assert output[3] == scalar(0.5)


if __name__ == "__main__":
    test_scalar_bits_and_bad_elements()
    test_lengths_buffers_and_aliases()
    print("batch buffers: PASS")
    native_folder = os.environ.get("RICEMATH_ELLIPTIC_MODULAR_PYO3_DIR")
    if native_folder:
        em.__path__.append(native_folder)
        importlib.import_module("pyrmathellipticmodular._native_pyo3")
        importlib.reload(em)
        test_scalar_bits_and_bad_elements()
        test_lengths_buffers_and_aliases()
        print("batch buffers with pyo3 backend: PASS")
