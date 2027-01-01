"""Table calls over one-dimensional native-double buffers, including strided views."""

from __future__ import annotations

import ctypes as ct
import importlib
import sys
from array import array
from typing import TYPE_CHECKING, cast

if TYPE_CHECKING:
    from _typeshed import ReadableBuffer

from ._errors import ERRORS
from ._native import LIB, ErrorDetail

__all__ = ["ellipe_batch", "ellipk_batch", "nome_batch", "parameter_from_nome_batch"]

for _name in __all__:
    _fn = getattr(LIB, "rm_elliptic_" + _name)
    _fn.restype = ct.c_int32
    _fn.argtypes = [
        ct.POINTER(ct.c_double),
        ct.c_size_t,
        ct.POINTER(ct.c_double),
        ct.c_size_t,
        ct.POINTER(ct.c_size_t),
        ct.POINTER(ErrorDetail),
    ]


def _view(buffer: object, *, writable: bool = False) -> memoryview[float]:
    readable: ReadableBuffer = cast("ReadableBuffer", buffer)
    view = memoryview(readable)
    if (
        view.ndim != 1
        or view.format not in ("d", "@d", "=d", "<d" if sys.byteorder == "little" else ">d")
        or view.itemsize != 8
    ):
        message = "expected a one-dimensional native-double buffer"
        raise TypeError(message)
    if writable and view.readonly:
        message = "output buffer must be writable"
        raise TypeError(message)
    normalized = view.cast("B").cast("d") if view.c_contiguous else view
    return cast("memoryview[float]", normalized)


def _call(name: str, inputs: object, output: object) -> None:
    source, target = _view(inputs), _view(output, writable=True)
    if len(source) != len(target):
        message = "input and output lengths must match"
        raise ValueError(message)
    # Copies also support readonly and strided buffers and avoid alignment and aliasing risks.
    values = array("d")
    values.frombytes(source.tobytes())
    result = array("d", [0.0]) * len(source)
    ctype = ct.c_double * len(source)
    index, detail = ct.c_size_t(), ErrorDetail()
    code = getattr(LIB, "rm_elliptic_" + name)(
        ctype.from_buffer(values),
        len(values),
        ctype.from_buffer(result),
        len(result),
        ct.byref(index),
        ct.byref(detail),
    )
    result_view = memoryview(result)
    if target.format in ("<d", ">d"):
        target[:] = memoryview(ctype.from_buffer(result))
    elif target.format == "@d":
        target[:] = result_view.cast("B").cast("@d")
    else:
        target[:] = result_view
    if code:
        detail.index = index.value
        detail.set |= 4
    if code:
        package = importlib.import_module("pyrmathellipticmodular")
        error_type = getattr(package, ERRORS[(code & 255) - 1].__name__)
        raise error_type(code, detail)


def ellipk_batch(inputs: object, output: object) -> None:
    """Fill output with scalar K bits; failures write NaN and raise with the first index."""
    _call("ellipk_batch", inputs, output)


def ellipe_batch(inputs: object, output: object) -> None:
    """Fill output with scalar E bits; failures write NaN and raise with the first index."""
    _call("ellipe_batch", inputs, output)


def nome_batch(inputs: object, output: object) -> None:
    """Fill output with scalar nome bits; failures write NaN and raise with the first index."""
    _call("nome_batch", inputs, output)


def parameter_from_nome_batch(inputs: object, output: object) -> None:
    """Fill output with scalar parameter bits; failures write NaN and raise with the first index."""
    _call("parameter_from_nome_batch", inputs, output)
