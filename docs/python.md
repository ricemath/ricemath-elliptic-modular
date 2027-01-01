# Python interface

## Install

```sh
pip install pyrmathellipticmodular
```

```python
import pyrmathellipticmodular
```

The package supports CPython 3.11 and later (`requires-python = ">=3.11"`). One abi3 wheel
serves all these versions. The workflow `.github/workflows/wheels.yml` builds wheels for Linux
x86_64 and aarch64 (manylinux and musllinux), macOS x86_64 and arm64, and Windows amd64. The
wheel has no runtime dependency.

To build the wheel from source, install Rust and maturin. Then run this command in the
`python/` folder of the repository:

```sh
maturin build --release --locked --out ../wheelhouse
```

Install the wheel from `wheelhouse/` with `pip install`.

The wheel does not hold the C library. The ctypes fallback looks for it in
this order: the path in `RICEMATH_ELLIPTIC_MODULAR_LIB`, then `_lib/` beside
`_native.py`, then `target/release/` beneath the repository root (checkout).

## Status

The import package is `pyrmathellipticmodular`. maturin builds its platform
wheels (`python/pyproject.toml`, `bindings = "pyo3"`, abi3 for CPython 3.11 and
later); the workflow `.github/workflows/wheels.yml` builds them with
maturin-action for Linux, macOS and Windows. The wheel uses the compiled pyo3
module `pyrmathellipticmodular._native_pyo3`: the package imports its functions
from that module. The wheel also holds the ctypes layer (`_native.py`,
`_functions.py`, `_errors.py`). The ctypes layer is the fallback: the package
uses it only when `_native_pyo3` is not importable, for example in a source
checkout. Both have the same names, signatures and error classes. The gate uses
pytest and ruff to check the package, replay, threads, and example. It builds
the wheel with maturin, installs it in a fresh virtual environment, checks that
`_native_pyo3` is the module in use, and replays the fixtures through it.

## Why ctypes

`ctypes` calls the existing C ABI without a Python extension build or a second
implementation of the mathematics. Python results therefore use the Rust core
and its `libm` calculations. See [the C API](c-api.md) for domains, conventions,
C layouts, and status codes.

## Setup

From the repository root, build the shared library and run the example:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-elliptic-modular-capi
PYTHONPATH=python python3 python/examples/example.py
```

`PYTHONPATH=python` makes the local package importable. The default library is
under `target/release/`: `libricemath_elliptic_modular_capi.so` on Linux,
`libricemath_elliptic_modular_capi.dylib` on macOS, or
`ricemath_elliptic_modular_capi.dll` on Windows. To select another build, set
`RICEMATH_ELLIPTIC_MODULAR_LIB` to its shared-library path before importing:

```sh
PYTHONPATH=python RICEMATH_ELLIPTIC_MODULAR_LIB=/absolute/path/libricemath_elliptic_modular_capi.so python3 python/examples/example.py
```

An explicit library path replaces the default; a load failure raises
`LibraryNotFoundError` and names all three locations. Use a library from the same
checkout so that all required C exports are present.

## API

Every public export in `__all__` has a row below. Function inputs use Python
`float` for real arguments and `complex` for complex arguments (real values can
also be supplied to complex arguments). Positional and named arguments are
supported. Names without a suffix call the f64 C functions. Each `_f32` twin
rounds inputs to binary32 at the C boundary and widens binary32 results to Python
`float`; complex components and record fields follow the same rule.

The parameter is `m = k²`. Angles are radians. Nome-based theta functions use
`q = exp(i*pi*tau)` and the principal fourth root, with `abs(q) <= 0.6`.
`theta_tau` instead accepts upper-half-plane `tau` and supports larger nomes
through modular transformation. Weierstrass periods are 1 and `tau`.

| Python name | C function or representation | Result or meaning |
|---|---|---|
| `EllipticModularError` | `C status and error detail` | Base exception for C failures |
| `Kind` | `rm_elliptic_error_kind` | IntEnum of the seven C error kinds |
| `LibraryNotFoundError` | `Shared-library loader` | OSError on library load failure |
| `NearLimitWarning` | `rm_elliptic_*_propagate` note 1 | UserWarning: an input is within 2 std_dev of its range end |
| `UncertainError` | `rm_elliptic_*_propagate` | ValueError base of the uncertain-call errors |
| `BadStdDevError` | `rm_elliptic_*_propagate` status 8 | A std_dev that is negative, infinite or NaN |
| `BadCorrelationError` | `rm_elliptic_*_propagate` status 9 | A correlation matrix that is not valid |
| `UnavailableError` | `rm_elliptic_*_propagate` status 10 | No output has an uncertain value |
| `SnCnDnUncertain` | `rm_elliptic_jacobi_sn_cn_dn_propagate` | Frozen record: sn, cn, dn (uncertain or None) and `unavailable` |
| `SnCnDn` | `rm_elliptic_sn_cn_dn / rm_elliptic_sn_cn_dn_f32` | Frozen record: sn, cn, dn (float) |
| `SnCnDnComplex` | `rm_elliptic_sn_cn_dn_complex / rm_elliptic_sn_cn_dn_complex_f32` | Frozen record: sn, cn, dn (complex) |
| `Theta` | `rm_elliptic_theta / rm_elliptic_theta_f32` | Frozen record: theta1, theta2, theta3, theta4 (complex) |
| `Reduced` | `rm_elliptic_reduced / rm_elliptic_reduced_f32` | Frozen record: tau (complex), a, b, c, d, eta_root (int) |
| `InvalidInputError` | `C error kind 1` | Invalid input to the C API |
| `UnsupportedError` | `C error kind 2` | Valid input outside the implemented domain |
| `NoValueError` | `C error kind 3` | A result with no finite value |
| `NoConvergenceError` | `C error kind 4` | A numerical iteration did not converge |
| `NullPointerError` | `C error kind 5` | A required C pointer is null |
| `PanicError` | `C error kind 6` | The C boundary caught a panic |
| `UnknownError` | `C error kind 7` | An unknown C failure |
| `ellipk` | `rm_elliptic_ellipk` | (m) → float |
| `ellipk_f32` | `rm_elliptic_ellipk_f32` | (m) → float |
| `ellipe` | `rm_elliptic_ellipe` | (m) → float |
| `ellipe_f32` | `rm_elliptic_ellipe_f32` | (m) → float |
| `carlson_rf` | `rm_elliptic_carlson_rf` | (x, y, z) → float |
| `carlson_rf_f32` | `rm_elliptic_carlson_rf_f32` | (x, y, z) → float |
| `carlson_rd` | `rm_elliptic_carlson_rd` | (x, y, z) → float |
| `carlson_rd_f32` | `rm_elliptic_carlson_rd_f32` | (x, y, z) → float |
| `carlson_rc` | `rm_elliptic_carlson_rc` | (x, y) → float |
| `carlson_rc_f32` | `rm_elliptic_carlson_rc_f32` | (x, y) → float |
| `ellipf` | `rm_elliptic_ellipf` | (phi, m) → float |
| `ellipf_f32` | `rm_elliptic_ellipf_f32` | (phi, m) → float |
| `ellipe_incomplete` | `rm_elliptic_ellipe_incomplete` | (phi, m) → float |
| `ellipe_incomplete_f32` | `rm_elliptic_ellipe_incomplete_f32` | (phi, m) → float |
| `carlson_rj` | `rm_elliptic_carlson_rj` | (x, y, z, p) → float |
| `carlson_rj_f32` | `rm_elliptic_carlson_rj_f32` | (x, y, z, p) → float |
| `carlson_rg` | `rm_elliptic_carlson_rg` | (x, y, z) → float |
| `carlson_rg_f32` | `rm_elliptic_carlson_rg_f32` | (x, y, z) → float |
| `ellippi` | `rm_elliptic_ellippi` | (n, m) → float |
| `ellippi_f32` | `rm_elliptic_ellippi_f32` | (n, m) → float |
| `ellippi_incomplete` | `rm_elliptic_ellippi_incomplete` | (n, phi, m) → float |
| `ellippi_incomplete_f32` | `rm_elliptic_ellippi_incomplete_f32` | (n, phi, m) → float |
| `jacobi_sn_cn_dn` | `rm_elliptic_jacobi_sn_cn_dn` | (u, m) → SnCnDn |
| `jacobi_sn_cn_dn_f32` | `rm_elliptic_jacobi_sn_cn_dn_f32` | (u, m) → SnCnDn |
| `jacobi_sn` | `rm_elliptic_jacobi_sn` | (u, m) → float |
| `jacobi_sn_f32` | `rm_elliptic_jacobi_sn_f32` | (u, m) → float |
| `jacobi_cn` | `rm_elliptic_jacobi_cn` | (u, m) → float |
| `jacobi_cn_f32` | `rm_elliptic_jacobi_cn_f32` | (u, m) → float |
| `jacobi_dn` | `rm_elliptic_jacobi_dn` | (u, m) → float |
| `jacobi_dn_f32` | `rm_elliptic_jacobi_dn_f32` | (u, m) → float |
| `jacobi_sn_cn_dn_any_m` | `rm_elliptic_jacobi_sn_cn_dn_any_m` | (u, m) → SnCnDn |
| `jacobi_sn_cn_dn_any_m_f32` | `rm_elliptic_jacobi_sn_cn_dn_any_m_f32` | (u, m) → SnCnDn |
| `jacobi_sn_any_m` | `rm_elliptic_jacobi_sn_any_m` | (u, m) → float |
| `jacobi_sn_any_m_f32` | `rm_elliptic_jacobi_sn_any_m_f32` | (u, m) → float |
| `jacobi_cn_any_m` | `rm_elliptic_jacobi_cn_any_m` | (u, m) → float |
| `jacobi_cn_any_m_f32` | `rm_elliptic_jacobi_cn_any_m_f32` | (u, m) → float |
| `jacobi_dn_any_m` | `rm_elliptic_jacobi_dn_any_m` | (u, m) → float |
| `jacobi_dn_any_m_f32` | `rm_elliptic_jacobi_dn_any_m_f32` | (u, m) → float |
| `jacobi_am` | `rm_elliptic_jacobi_am` | (u, m) → float |
| `jacobi_am_f32` | `rm_elliptic_jacobi_am_f32` | (u, m) → float |
| `jacobi_arcsn` | `rm_elliptic_jacobi_arcsn` | (x, m) → float |
| `jacobi_arcsn_f32` | `rm_elliptic_jacobi_arcsn_f32` | (x, m) → float |
| `jacobi_arccn` | `rm_elliptic_jacobi_arccn` | (x, m) → float |
| `jacobi_arccn_f32` | `rm_elliptic_jacobi_arccn_f32` | (x, m) → float |
| `jacobi_arcdn` | `rm_elliptic_jacobi_arcdn` | (x, m) → float |
| `jacobi_arcdn_f32` | `rm_elliptic_jacobi_arcdn_f32` | (x, m) → float |
| `jacobi_epsilon` | `rm_elliptic_jacobi_epsilon` | (u, m) → float |
| `jacobi_epsilon_f32` | `rm_elliptic_jacobi_epsilon_f32` | (u, m) → float |
| `jacobi_zeta` | `rm_elliptic_jacobi_zeta` | (u, m) → float |
| `jacobi_zeta_f32` | `rm_elliptic_jacobi_zeta_f32` | (u, m) → float |
| `jacobi_sn_cn_dn_complex` | `rm_elliptic_jacobi_sn_cn_dn_complex` | (z, m) → SnCnDnComplex |
| `jacobi_sn_cn_dn_complex_f32` | `rm_elliptic_jacobi_sn_cn_dn_complex_f32` | (z, m) → SnCnDnComplex |
| `jacobi_sn_complex` | `rm_elliptic_jacobi_sn_complex` | (z, m) → complex |
| `jacobi_sn_complex_f32` | `rm_elliptic_jacobi_sn_complex_f32` | (z, m) → complex |
| `jacobi_cn_complex` | `rm_elliptic_jacobi_cn_complex` | (z, m) → complex |
| `jacobi_cn_complex_f32` | `rm_elliptic_jacobi_cn_complex_f32` | (z, m) → complex |
| `jacobi_dn_complex` | `rm_elliptic_jacobi_dn_complex` | (z, m) → complex |
| `jacobi_dn_complex_f32` | `rm_elliptic_jacobi_dn_complex_f32` | (z, m) → complex |
| `reduce_tau` | `rm_elliptic_reduce_tau` | (tau) → Reduced |
| `reduce_tau_f32` | `rm_elliptic_reduce_tau_f32` | (tau) → Reduced |
| `dedekind_eta` | `rm_elliptic_dedekind_eta` | (tau) → complex |
| `dedekind_eta_f32` | `rm_elliptic_dedekind_eta_f32` | (tau) → complex |
| `nome` | `rm_elliptic_nome` | (m) → float |
| `nome_f32` | `rm_elliptic_nome_f32` | (m) → float |
| `parameter_from_nome` | `rm_elliptic_parameter_from_nome` | (q) → float |
| `parameter_from_nome_f32` | `rm_elliptic_parameter_from_nome_f32` | (q) → float |
| `ellipk_batch` | `rm_elliptic_ellipk_batch` | (inputs, output) → None |
| `ellipe_batch` | `rm_elliptic_ellipe_batch` | (inputs, output) → None |
| `nome_batch` | `rm_elliptic_nome_batch` | (inputs, output) → None |
| `parameter_from_nome_batch` | `rm_elliptic_parameter_from_nome_batch` | (inputs, output) → None |
| `theta1` | `rm_elliptic_theta1` | (z, q) → complex |
| `theta1_f32` | `rm_elliptic_theta1_f32` | (z, q) → complex |
| `theta2` | `rm_elliptic_theta2` | (z, q) → complex |
| `theta2_f32` | `rm_elliptic_theta2_f32` | (z, q) → complex |
| `theta3` | `rm_elliptic_theta3` | (z, q) → complex |
| `theta3_f32` | `rm_elliptic_theta3_f32` | (z, q) → complex |
| `theta4` | `rm_elliptic_theta4` | (z, q) → complex |
| `theta4_f32` | `rm_elliptic_theta4_f32` | (z, q) → complex |
| `eisenstein_e4` | `rm_elliptic_eisenstein_e4` | (tau) → complex |
| `eisenstein_e4_f32` | `rm_elliptic_eisenstein_e4_f32` | (tau) → complex |
| `eisenstein_e6` | `rm_elliptic_eisenstein_e6` | (tau) → complex |
| `eisenstein_e6_f32` | `rm_elliptic_eisenstein_e6_f32` | (tau) → complex |
| `modular_discriminant` | `rm_elliptic_modular_discriminant` | (tau) → complex |
| `modular_discriminant_f32` | `rm_elliptic_modular_discriminant_f32` | (tau) → complex |
| `klein_j` | `rm_elliptic_klein_j` | (tau) → complex |
| `klein_j_f32` | `rm_elliptic_klein_j_f32` | (tau) → complex |
| `weierstrass_g2` | `rm_elliptic_weierstrass_g2` | (tau) → complex |
| `weierstrass_g2_f32` | `rm_elliptic_weierstrass_g2_f32` | (tau) → complex |
| `weierstrass_g3` | `rm_elliptic_weierstrass_g3` | (tau) → complex |
| `weierstrass_g3_f32` | `rm_elliptic_weierstrass_g3_f32` | (tau) → complex |
| `weierstrass_p` | `rm_elliptic_weierstrass_p` | (z, tau) → complex |
| `weierstrass_p_f32` | `rm_elliptic_weierstrass_p_f32` | (z, tau) → complex |
| `weierstrass_p_prime` | `rm_elliptic_weierstrass_p_prime` | (z, tau) → complex |
| `weierstrass_p_prime_f32` | `rm_elliptic_weierstrass_p_prime_f32` | (z, tau) → complex |
| `eisenstein_e2` | `rm_elliptic_eisenstein_e2` | (tau) → complex |
| `eisenstein_e2_f32` | `rm_elliptic_eisenstein_e2_f32` | (tau) → complex |
| `theta1_prime` | `rm_elliptic_theta1_prime` | (z, q) → complex |
| `theta1_prime_f32` | `rm_elliptic_theta1_prime_f32` | (z, q) → complex |
| `theta2_prime` | `rm_elliptic_theta2_prime` | (z, q) → complex |
| `theta2_prime_f32` | `rm_elliptic_theta2_prime_f32` | (z, q) → complex |
| `theta3_prime` | `rm_elliptic_theta3_prime` | (z, q) → complex |
| `theta3_prime_f32` | `rm_elliptic_theta3_prime_f32` | (z, q) → complex |
| `theta4_prime` | `rm_elliptic_theta4_prime` | (z, q) → complex |
| `theta4_prime_f32` | `rm_elliptic_theta4_prime_f32` | (z, q) → complex |
| `theta_tau` | `rm_elliptic_theta_tau` | (z, tau) → Theta |
| `theta_tau_f32` | `rm_elliptic_theta_tau_f32` | (z, tau) → Theta |
| `weierstrass_zeta` | `rm_elliptic_weierstrass_zeta` | (z, tau) → complex |
| `weierstrass_zeta_f32` | `rm_elliptic_weierstrass_zeta_f32` | (z, tau) → complex |
| `weierstrass_sigma` | `rm_elliptic_weierstrass_sigma` | (z, tau) → complex |
| `weierstrass_sigma_f32` | `rm_elliptic_weierstrass_sigma_f32` | (z, tau) → complex |
| `curve_discriminant` | `rm_elliptic_curve_discriminant` | (a, b) → int |
| `curve_j_invariant` | `rm_elliptic_curve_j_invariant` | (a, b) → float |
| `curve_j_invariant_fraction` | `rm_elliptic_curve_j_invariant_fraction` | (a, b) → tuple[int, int] |
| `curve_is_on_curve` | `rm_elliptic_curve_is_on_curve` | (a, b, p, point, int] | None) → bool |
| `curve_neg` | `rm_elliptic_curve_neg` | (a, b, p, point, int] | None) → tuple[int, int] | None |
| `curve_double` | `rm_elliptic_curve_double` | (a, b, p, point, int] | None) → tuple[int, int] | None |
| `curve_add` | `rm_elliptic_curve_add` | (a, b, p, p1, int] | None, p2, int] | None) → tuple[int, int] | None |
| `curve_scalar_mul` | `rm_elliptic_curve_scalar_mul` | (a, b, p, point, int] | None, k) → tuple[int, int] | None |
| `curve_point_count_work_len` | `rm_elliptic_curve_point_count_work_len` | (p) → int |
| `curve_is_prime` | `rm_elliptic_curve_is_prime` | (n) → bool |
| `curve_point_count` | `rm_elliptic_curve_point_count` | (a, b, p) → int |
| `curve_point_count_legendre` | `rm_elliptic_curve_point_count_legendre` | (a, b, p) → int |
| `curve_point_count_bsgs` | `rm_elliptic_curve_point_count_bsgs` | (a, b, p) → int |
| `frobenius_trace` | `rm_elliptic_frobenius_trace` | (p, count) → int |
| `sato_tate_angle` | `rm_elliptic_sato_tate_angle` | (a_p, p) → float |
| `euler_factor` | `rm_elliptic_euler_factor` | (a_p, p, good, s) → float |
| `l_coefficients` | `rm_elliptic_l_coefficients` | (ap, bad) → list[int] |
| `l_series` | `rm_elliptic_l_series` | (coeffs, s) → tuple[float, float] |
| `l_value_at_1` | `rm_elliptic_l_value_at_1` | (coeffs, conductor, root_number) → tuple[float, float] |

`__version__` reports `rm_elliptic_version()` as a string. It is metadata outside
`__all__`. C helpers for the theta limit, reduction limit, and automorphy factor
are not public Python functions; the reduction record provides its matrix.

All C failures raise `EllipticModularError` subclasses. `InvalidInputError`,
`UnsupportedError`, and `NullPointerError` are also `ValueError` subclasses;
`NoValueError`, `NoConvergenceError`, and `PanicError` are also `ArithmeticError`
subclasses. `UnknownError` represents C kind 7. Argument binding can also raise
Python `TypeError` before the C call.

Every C error exception has `status` (full integer C code), `kind` (`Kind`),
`kind_name` (C kind string), `name` (the C detail's core field name), `reason`
(core reason string), and `position` (zero-based C argument position or `None`).
The optional attributes `expected`, `found`, `index`, `expected_value`, and
`found_value` exist only when their corresponding C detail bits are set. An
absent field name or reason is an empty string. No shared last-error record is
used.

## Curves over a prime field

These functions work on `y^2 = x^3 + a x + b` with whole-number `a` and `b`. They have no `float` form. A point is `None` (the point at infinity) or a pair `(x, y)` of whole numbers. They need the C library (ctypes layer); the pyo3 module has no curve functions yet, but the package gives these names in both cases.

```python
import pyrmathellipticmodular as m

m.curve_point_count(-16, 16, 101)         # 99, the number of points over F_101
m.frobenius_trace(101, 99)                # 3, which is 101 + 1 - 99
m.curve_scalar_mul(1, 1, 101, (0, 1), 2)  # (76, 62)
m.sato_tate_angle(-2, 5)                  # 2.0344439357957027
```

| Function | What it gives |
|---|---|
| `curve_discriminant(a, b)`, `curve_j_invariant(a, b)`, `curve_j_invariant_fraction(a, b)` | exact discriminant, j-invariant as float, as reduced `(num, den)` |
| `curve_is_on_curve(a, b, p, pt)`, `curve_neg`, `curve_double`, `curve_add(a, b, p, p1, p2)`, `curve_scalar_mul(a, b, p, pt, k)` | point arithmetic over `F_p` |
| `curve_point_count`, `curve_point_count_legendre`, `curve_point_count_bsgs` `(a, b, p)` | number of points; the work memory is made for you |
| `curve_point_count_work_len(p)`, `curve_is_prime(n)` | work length, primality |
| `frobenius_trace(p, count)`, `sato_tate_angle(a_p, p)`, `euler_factor(a_p, p, good, s)` | trace, angle, Euler factor |
| `l_coefficients(ap, bad)`, `l_series(coeffs, s)`, `l_value_at_1(coeffs, conductor, root_number)` | coefficients; `(value, tail_bound)` |

An invalid input (for example `p` not prime) raises `InvalidInputError`. The test is `python/tests/test_curve.py`; it reads `tests/data/curve.tsv` in place.

## Threads

The C library has no stored state. Each Python call creates its own output and
error detail structs. `ctypes.CDLL` releases the interpreter lock during the
native call. Calls from separate threads therefore keep results and error
records separate. This does not promise a speedup for short calls.

`python/tests/test_threads.py` uses eight workers to call every function and
precision represented by the native fixture result stream four times. It
compares each result bit for bit with a serial run, and checks the same exception
class, `status`, and `name` for errors. The test must finish within 20 seconds.

## Equal bits

Python performs no elliptic or modular calculations itself. The wrapper passes
arguments to the C library and returns its results. For f64 the returned Python
values preserve the Rust bits, including signed zero; for f32 the results are
exactly widened to f64. Complex results preserve both components, and records
preserve each field.

`python/tests/test_replay.py` replays every native `R` row from the path in
`RICEMATH_ELLIPTIC_MODULAR_RESULTS`, validates the final `END` count, and compares
bits, status codes, and field names. The gate generates this stream from the
Rust fixture replay; the Python tests do not regenerate or edit oracle fixtures.
The thread comparison tests repeatability against serial calls, while the
fixture replay separately checks agreement with the Rust results.

## Uncertain numbers

The plain call does not change. Real-input functions that `uncertainty-scope.md` marks in scope also
accept objects with the attributes `nominal` and `std_dev`, in any argument and mixed with plain
numbers. The plain path runs first; the attributes are read only after it raised `TypeError`. The
package never imports an uncertainty library.

```python
em.ellipk(0.5)                   # plain call
em.ellipk(Uncertain(0.5, 0.01))  # uncertain call, same name
```

The value has the bits of the plain call. The result is `value + sum(g[i] * (x[i] - x[i].nominal))`,
made with the operators of your objects, so correlations survive. The gradient g, the warnings and
the unavailable outputs come from the C functions that end in `_propagate`. When two inputs are
correlated and their type has a `covariance(a, b)` method, the correlation matrix goes to the C call;
the same object in two arguments has correlation 1. Batch arrays, `_f32` functions and complex
functions take no uncertain number.

## Example

[python/examples/example.py](../python/examples/example.py) imports only `sys`
and the package. It prints scalar, complex, record, f32, and error results using
the formats of [the C example](../capi/examples/example.c).
`python/tests/test_example.py` runs it in a subprocess and checks its output
against this nonempty block and the block in [the C guide](c-api.md).

<!-- expected output of python/examples/example.py -->
```text
ellipk: 1.8540746773013717
ellipe: 1.3506438810476753
nome: 0.043213918263772251
jacobi_sn_cn_dn: 0.2934127331684554 0.95598586182778711 0.97824050417436126
theta3: 1.2001458155453337 -0.0080318493948845285
klein_j: 1728.0000000000036 0
reduce_tau: -0.30769230769230765 1.5384615384615379 -4 1 3 -1 20
ellipk_f32: 1.8540746
theta3 error: code=514 kind=2 name=unsupported position=1 field=q reason=modulus exceeds THETA_Q_MAX
ellipk error: code=3 kind=3 name=no_value
```

## Forms with uncertainty that are not in this language yet

These Rust forms return marginal real-field deviations or measure the Euler exponent.
The C interface and its language bindings expose these forms in a separate update.

| Rust name | Reason |
| --- | --- |
| `euler_factor_u` | not exported, the C form comes with its own task. |
| `l_series_u` | not exported, the C form comes with its own task. |
| `jacobi_sn_cn_dn_complex_u` | not exported, the C form comes with its own task. |
| `jacobi_sn_complex_u` | not exported, the C form comes with its own task. |
| `jacobi_cn_complex_u` | not exported, the C form comes with its own task. |
| `jacobi_dn_complex_u` | not exported, the C form comes with its own task. |
