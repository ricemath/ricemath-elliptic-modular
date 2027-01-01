"""Table calls over one-dimensional native-double buffers, including strided views."""

import ctypes as ct
from array import array

from ._errors import check
from ._native import LIB, ErrorDetail

__all__ = ["ellipk_batch", "ellipe_batch", "nome_batch", "parameter_from_nome_batch"]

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


def _view(buffer: object, *, writable: bool = False) -> memoryview:
    view = memoryview(buffer)
    if view.ndim != 1 or view.format not in ("d", "@d", "=d") or view.itemsize != 8:
        raise TypeError("expected a one-dimensional native-double buffer")
    if writable and view.readonly:
        raise TypeError("output buffer must be writable")
    return view


def _call(name: str, input: object, output: object) -> None:
    source, target = _view(input), _view(output, writable=True)
    if len(source) != len(target):
        raise ValueError("input and output lengths must match")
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
    target[:] = memoryview(result)
    if code:
        detail.index = index.value
        detail.set |= 4
    check(code, detail)


def ellipk_batch(input: object, output: object) -> None:
    """Fill output with scalar K bits; failures write NaN and raise with the first index."""
    _call("ellipk_batch", input, output)


def ellipe_batch(input: object, output: object) -> None:
    """Fill output with scalar E bits; failures write NaN and raise with the first index."""
    _call("ellipe_batch", input, output)


def nome_batch(input: object, output: object) -> None:
    """Fill output with scalar nome bits; failures write NaN and raise with the first index."""
    _call("nome_batch", input, output)


def parameter_from_nome_batch(input: object, output: object) -> None:
    """Fill output with scalar parameter bits; failures write NaN and raise with the first index."""
    _call("parameter_from_nome_batch", input, output)
