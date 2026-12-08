# pyrmathellipticmodular

This package calculates elliptic integrals, Jacobi elliptic functions, Jacobi theta functions and modular functions in Python.
It is for engineers and scientists.
It uses the arithmetic-geometric mean (AGM), the descending Landen transformation and q-series.
A compiled Rust core does all calculations.
Each function is validated against high-precision reference values.

## Install

```sh
pip install pyrmathellipticmodular
```

- Python: CPython 3.11 or later (`requires-python = ">=3.11"`). One abi3 wheel serves all these versions.
- Wheels: Linux x86_64 and aarch64 (manylinux and musllinux), macOS x86_64 and arm64, and Windows amd64.
- The wheel has no runtime dependency. It holds the compiled module `pyrmathellipticmodular._native_pyo3`.

Read the [install guide](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/python-notes.md).

## Example

This example calculates K and E at the parameter `m = 1/2`.
Then it calculates sn, cn and dn, and Klein j at `tau = i`.
At the end, it catches the error for the pole of K at `m = 1`.

```python
import pyrmathellipticmodular as em

m = 0.5
print(em.ellipk(m))
print(em.ellipe(m))
r = em.jacobi_sn_cn_dn(0.3, m)
print(r.sn, r.cn, r.dn)
print(em.klein_j(1j))
try:
    em.ellipk(1.0)
except em.NoValueError as error:
    print(type(error).__name__, error.kind.name)
```

Output:

```text
1.8540746773013717
1.3506438810476753
0.2934127331684554 0.9559858618277871 0.9782405041743613
(1728.0000000000036+0j)
NoValueError NO_VALUE
```

## What you can calculate

The parameter is `m = k²`. Angles are in radians.
Each function has an `_f32` twin that calculates in binary32 and returns a Python `float` or `complex`.

- Complete elliptic integrals: `ellipk` (K), `ellipe` (E), `ellippi` (Π).
- Incomplete elliptic integrals: `ellipf` (F), `ellipe_incomplete` (E), `ellippi_incomplete` (Π).
- Carlson symmetric integrals: `carlson_rf`, `carlson_rd`, `carlson_rc`, `carlson_rj`, `carlson_rg`.
- Real Jacobi functions for `m` in [0, 1]: `jacobi_sn_cn_dn`, `jacobi_sn`, `jacobi_cn`, `jacobi_dn`, `jacobi_am`.
- Real Jacobi functions for any real `m`: `jacobi_sn_cn_dn_any_m`, `jacobi_sn_any_m`, `jacobi_cn_any_m`, `jacobi_dn_any_m`.
- Inverse Jacobi functions: `jacobi_arcsn`, `jacobi_arccn`, `jacobi_arcdn`.
- Jacobi epsilon and zeta: `jacobi_epsilon`, `jacobi_zeta`.
- Complex Jacobi functions: `jacobi_sn_cn_dn_complex`, `jacobi_sn_complex`, `jacobi_cn_complex`, `jacobi_dn_complex`.
- Nome and parameter: `nome` (q from m), `parameter_from_nome` (m from q).
- Theta functions of the nome `q`, with `abs(q) <= 0.6`: `theta1` to `theta4`, `theta1_prime` to `theta4_prime`.
- Theta functions of `tau` in the upper half-plane: `theta_tau` (all four, with modular transformation).
- Modular reduction: `reduce_tau` (tau in the fundamental domain of SL(2, Z), with its matrix).
- Modular forms: `dedekind_eta`, `eisenstein_e2`, `eisenstein_e4`, `eisenstein_e6`, `modular_discriminant`, `klein_j`.
- Weierstrass functions with periods 1 and `tau`: `weierstrass_g2`, `weierstrass_g3`, `weierstrass_p`, `weierstrass_p_prime`, `weierstrass_zeta`, `weierstrass_sigma`.

The records `SnCnDn`, `SnCnDnComplex`, `Theta` and `Reduced` are frozen.
`__version__` gives the version of the Rust core.

## Errors and number types

Real arguments are Python `float`. Complex arguments are Python `complex`.
You can also give a real value to a complex argument.
Positional and named arguments are both accepted.
A wrong argument type raises `TypeError` before the calculation.

Each calculation failure raises a subclass of `EllipticModularError`:

- `InvalidInputError`: invalid input, for example NaN or `m > 1` for K. It is also a `ValueError`.
- `UnsupportedError`: valid input outside the implemented domain, for example `0.6 < abs(q) < 1`. It is also a `ValueError`.
- `NullPointerError`: a required pointer is null. It is also a `ValueError`.
- `NoValueError`: a pole or a result that is not finite. It is also an `ArithmeticError`.
- `NoConvergenceError`: an iteration did not converge. It is also an `ArithmeticError`.
- `PanicError`: the core caught a panic. It is also an `ArithmeticError`.
- `UnknownError`: an unknown failure.

Each error has the attributes `status`, `kind` (the `Kind` IntEnum), `kind_name`, `name`, `reason` and `position`.
`LibraryNotFoundError` (an `OSError`) occurs only in the ctypes fallback, when it cannot load the C library.

## Accuracy

The f64 results are the bits of the Rust core, signed zero included.
The f32 results are widened to `float` without change.
The [validation report](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/validation-report.json) has 1,649 f64 rows (118 error cases) and 1,571 f32 rows (148 error cases).
It compares with mpmath at 60 digits, with scipy.special where available, and with identities.
The `worst` value of the report is the measured error divided by `eps * scale`; it is not a guarantee of relative error.
The [Python guide](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/python.md) gives the full interface.

## Rust core

The package calls the Rust crate [`ricemath-elliptic-modular`](https://crates.io/crates/ricemath-elliptic-modular).
Python does no elliptic or modular calculation itself.

## Licence

`MIT OR Apache-2.0`.
