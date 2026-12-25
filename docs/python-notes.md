# pyrmathellipticmodular: notes for Python users

The [Python guide](python.md) lists all functions.

## Real number types

A real argument accepts `float`, `int` and other real number objects, such as `Fraction` and `Decimal`.
A `str` or a `complex` raises `TypeError`.

```python
from fractions import Fraction

import pyrmathellipticmodular as em

assert em.ellipk(Fraction(1, 2)) == em.ellipk(0.5)
assert em.ellipk(0) == em.ellipk(0.0)
```

## Complex number types

A complex argument gets the value of `complex(v)`.
Thus it accepts `int`, `float`, `complex` and also a string such as `"1j"`.

```python
import pyrmathellipticmodular as em

assert em.klein_j("1j") == em.klein_j(1j)
```

## The f32 functions

Each function has a twin with the suffix `_f32`, such as `ellipk_f32`.
The twin rounds each input to binary32 and calculates in binary32.
It returns a Python `float`, `complex` or record with the widened result.

```python
import pyrmathellipticmodular as em

assert em.ellipk_f32(0.5) != em.ellipk(0.5)
assert type(em.ellipk_f32(0.5)) is float
```

## No arrays

Each call takes single numbers.
A list, a tuple or an `array.array` raises `TypeError` for a real argument.
Use a loop or a list comprehension for many values.

```python
import pyrmathellipticmodular as em

values = [em.ellipk(m) for m in (0.1, 0.5, 0.9)]
```

## NaN and infinity

The functions do not pass NaN through.
For example, `ellipk` raises `InvalidInputError` for NaN and for infinity.
A pole raises `NoValueError`.

```python
import math

import pyrmathellipticmodular as em

for m in (math.nan, math.inf):
    try:
        em.ellipk(m)
    except em.InvalidInputError as error:
        print(error.name, error.reason)
```

## Exceptions

All calculation errors are subclasses of `EllipticModularError`.
The `kind` attribute holds the C status kind.

| Exception | Also a subclass of | C status kind | Rust `Error` variant |
|---|---|---|---|
| `InvalidInputError` | `ValueError` | 1 | `InvalidInput` |
| `UnsupportedError` | `ValueError` | 2 | `Unsupported` |
| `NoValueError` | `ArithmeticError` | 3 | `NoValue` |
| `NoConvergenceError` | `ArithmeticError` | 4 | `NoConvergence` |
| `NullPointerError` | `ValueError` | 5 | none |
| `PanicError` | `ArithmeticError` | 6 | none (a caught panic) |
| `UnknownError` | no other built-in class | 7 | a variant that the binding does not know |

`status` is the full C status code.
`position` is the zero-based argument position or `None`.

```python
import pyrmathellipticmodular as em

try:
    em.theta3(0, 0.7)
except ValueError as error:
    assert isinstance(error, em.UnsupportedError)
    assert (error.status, error.name, error.position) == (514, "q", 1)
```

## Keyword arguments

You can give arguments by position or by name.
No argument has a default value.

```python
import pyrmathellipticmodular as em

assert em.jacobi_sn(u=0.3, m=0.5) == em.jacobi_sn(0.3, 0.5)
```

## Threads and the GIL

The compiled module releases the GIL while it calculates.
The ctypes layer also releases the GIL during each C call.
The library keeps no state, so you can call it from many threads.
This does not promise more speed for short calls.

## Compiled module or ctypes layer

The package uses the compiled pyo3 module when it can import it.
If not, it uses the ctypes layer over the C library.
Both have the same names, signatures and exception classes.
The private attribute `_backend` shows which one is in use.

```python
import pyrmathellipticmodular as em

print("ctypes layer" if em._backend is None else em._backend.__name__)
```

## Differences from the Rust API

- All functions are in one namespace. The Rust crate puts them in modules.
- The suffix `_f32` selects binary32. The Rust functions are generic over the float type.
- An error raises an exception. Rust returns a `Result`.
- Complex values are Python `complex`, not the Rust `Complex` type.
- Functions with more than one result return a frozen record, not a tuple or an array.
- The parameter is `m = k²`, and angles are in radians.

## Result records

The records are `SnCnDn`, `SnCnDnComplex`, `Theta` and `Reduced`.
Read the values by field name.
You cannot unpack a record or change it.
Use `dataclasses.astuple` when you need a tuple.

```python
from dataclasses import astuple

import pyrmathellipticmodular as em

result = em.jacobi_sn_cn_dn(0.3, 0.5)
sn, cn, dn = astuple(result)
assert sn == result.sn
```

## Equal bits

The f64 results have the same bits as the results of the Rust core, signed zero included.
`__version__` gives the version of the Rust core.

## Source package and free-threaded Python

The source package holds the Rust sources and no built C library; the C functions come from the module file, which keeps them through `python/pyo3/src/keep.rs` (made by `tools/gen_keep.py`). The free-threaded wheel is built with `--no-default-features --features free-threaded`, so it has no `abi3` and the module declares that it does not need the GIL. Both are built by `.github/workflows/wheels.yml` as artifacts named `extra-...`, and the `publish` job does not take them.
