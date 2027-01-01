# pyrmathellipticmodular

**Languages:** [Rust](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/perl.md) | [COBOL](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/cobol/README.md) | [Java](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/vb/README.md)

This library calculates a group of special math functions. They are called elliptic functions, theta functions and modular functions.
An engineer or a scientist uses them when a plain sine or cosine is not enough.
One example is a pendulum that swings far. Its time for one swing needs an elliptic integral.
Another example is the length of the curve of an ellipse.
You give the library a number. It gives back the value, or a clear error when the input is not valid.
It works with `float` (64-bit) numbers. Each function also has an `_f32` form that works in 32-bit.

This package is the Python form of the library. You need no knowledge of Rust to use it. A compiled core does the calculations.

## Install
```sh
pip install pyrmathellipticmodular
```

- **Python:** CPython 3.11 or later. One wheel serves all these versions.
- **Platforms:** Linux (x86_64 and aarch64), macOS (x86_64 and arm64) and Windows (amd64).
- **Dependencies:** none.
- **Import line:** `import pyrmathellipticmodular as em`

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows (CPython 3.11 or later) | wheel (`abi3`) | on PyPI |
| Any system with Rust (for example FreeBSD, riscv64 or ppc64le) | source package | build from source if registry lacks this version |
| Free-threaded Python 3.14t | wheel (no `abi3`) | build from source if registry lacks this version |

Read the [install guide](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/python-notes.md).

## Quick start
This program calculates K and E at `m = 0.5`, then sn, cn and dn, then Klein j at `tau = i`.

```python
import pyrmathellipticmodular as em

m = 0.5
print(em.ellipk(m))
print(em.ellipe(m))
r = em.jacobi_sn_cn_dn(0.3, m)
print(r.sn, r.cn, r.dn)
print(em.klein_j(1j))
```
```text
1.8540746773013717
1.3506438810476753
0.2934127331684554 0.9559858618277871 0.9782405041743613
(1728.0000000000036+0j)
```

This program shows an error. K is infinite at `m = 1`, so the call raises an exception.

```python
import pyrmathellipticmodular as em

try:
    em.ellipk(1.0)
except em.NoValueError as error:
    print(type(error).__name__, error.kind.name)
```
```text
NoValueError NO_VALUE
```

## Functions

The parameter `m` is `k²`, the square of the modulus `k`. Angles are in radians. Each function has an `_f32` form, for example `ellipk_f32`. It has the same inputs. It calculates in 32-bit and gives a Python `float` or `complex`.

[`ellipk`](#ellipk) · [`ellipe`](#ellipe) · [`ellippi`](#ellippi) · [`ellipf`](#ellipf) · [`ellipe_incomplete`](#ellipe_incomplete) · [`ellippi_incomplete`](#ellippi_incomplete) · [`carlson_rf`](#carlson_rf) · [`carlson_rd`](#carlson_rd) · [`carlson_rc`](#carlson_rc) · [`carlson_rj`](#carlson_rj) · [`carlson_rg`](#carlson_rg) · [`jacobi_sn_cn_dn`](#jacobi_sn_cn_dn) · [`jacobi_sn`](#jacobi_sn) · [`jacobi_cn`](#jacobi_cn) · [`jacobi_dn`](#jacobi_dn) · [`jacobi_sn_cn_dn_any_m`](#jacobi_sn_cn_dn_any_m) · [`jacobi_sn_any_m`](#jacobi_sn_any_m) · [`jacobi_cn_any_m`](#jacobi_cn_any_m) · [`jacobi_dn_any_m`](#jacobi_dn_any_m) · [`jacobi_am`](#jacobi_am) · [`jacobi_arcsn`](#jacobi_arcsn) · [`jacobi_arccn`](#jacobi_arccn) · [`jacobi_arcdn`](#jacobi_arcdn) · [`jacobi_epsilon`](#jacobi_epsilon) · [`jacobi_zeta`](#jacobi_zeta) · [`jacobi_sn_cn_dn_complex`](#jacobi_sn_cn_dn_complex) · [`jacobi_sn_complex`](#jacobi_sn_complex) · [`jacobi_cn_complex`](#jacobi_cn_complex) · [`jacobi_dn_complex`](#jacobi_dn_complex) · [`nome`](#nome) · [`parameter_from_nome`](#parameter_from_nome) · [`ellipk_batch`](#ellipk_batch) · [`ellipe_batch`](#ellipe_batch) · [`nome_batch`](#nome_batch) · [`parameter_from_nome_batch`](#parameter_from_nome_batch) · [`theta1`](#theta1) · [`theta2`](#theta2) · [`theta3`](#theta3) · [`theta4`](#theta4) · [`theta1_prime`](#theta1_prime) · [`theta2_prime`](#theta2_prime) · [`theta3_prime`](#theta3_prime) · [`theta4_prime`](#theta4_prime) · [`theta_tau`](#theta_tau) · [`dedekind_eta`](#dedekind_eta) · [`eisenstein_e4`](#eisenstein_e4) · [`eisenstein_e6`](#eisenstein_e6) · [`modular_discriminant`](#modular_discriminant) · [`klein_j`](#klein_j) · [`eisenstein_e2`](#eisenstein_e2) · [`reduce_tau`](#reduce_tau) · [`weierstrass_g2`](#weierstrass_g2) · [`weierstrass_g3`](#weierstrass_g3) · [`weierstrass_p`](#weierstrass_p) · [`weierstrass_p_prime`](#weierstrass_p_prime) · [`weierstrass_zeta`](#weierstrass_zeta) · [`weierstrass_sigma`](#weierstrass_sigma) · [`curve_discriminant`](#curve_discriminant) · [`curve_j_invariant`](#curve_j_invariant) · [`curve_j_invariant_fraction`](#curve_j_invariant_fraction) · [`curve_is_on_curve`](#curve_is_on_curve) · [`curve_neg`](#curve_neg) · [`curve_double`](#curve_double) · [`curve_add`](#curve_add) · [`curve_scalar_mul`](#curve_scalar_mul) · [`curve_point_count_work_len`](#curve_point_count_work_len) · [`curve_is_prime`](#curve_is_prime) · [`curve_point_count`](#curve_point_count) · [`curve_point_count_legendre`](#curve_point_count_legendre) · [`curve_point_count_bsgs`](#curve_point_count_bsgs) · [`frobenius_trace`](#frobenius_trace) · [`sato_tate_angle`](#sato_tate_angle) · [`euler_factor`](#euler_factor) · [`l_coefficients`](#l_coefficients) · [`l_series`](#l_series) · [`l_value_at_1`](#l_value_at_1)
### `ellipk`
**In plain words:** Gives the quarter length of the swing path for a pendulum, in a scaled form. You need it when a problem has an ellipse shape or a large swing. The answer is the complete elliptic integral of the first kind, K.

- **Call:** `ellipk(m: float) -> float` _f32 form: `ellipk_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | `float` | none | parameter, m = k² | finite, m ≤ 1 |
- **Result:** `float`, no unit. It is greater than 0. It is pi/2 when `m` is 0.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite; `m` is more than 1. Fix: Give finite numbers; Give `m` that is 1 or less. `NoValueError` (an `ArithmeticError`): `m` is 1 (K is infinite). Fix: Give `m` less than 1. `NoConvergenceError` (an `ArithmeticError`): an iteration did not settle (rare). Fix: Change the input a little.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.ellipk(0.5))
```
```text
1.8540746773013717
```
- **Method:** Arithmetic-geometric mean (AGM).
### `ellipe`
**In plain words:** Gives the arc length of an ellipse, in a scaled form. You need it when you must find how long the curve of an ellipse is. The answer is the complete elliptic integral of the second kind, E.

- **Call:** `ellipe(m: float) -> float` _f32 form: `ellipe_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | `float` | none | parameter, m = k² | finite, m ≤ 1 |
- **Result:** `float`, no unit. It is pi/2 when `m` is 0 and 1 when `m` is 1.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite; `m` is more than 1. Fix: Give finite numbers; Give `m` that is 1 or less. `NoConvergenceError` (an `ArithmeticError`): an iteration did not settle (rare). Fix: Change the input a little.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.ellipe(0.5))
```
```text
1.3506438810476753
```
- **Method:** Arithmetic-geometric mean (AGM) with a running sum.
### `ellippi`
**In plain words:** Gives the complete elliptic integral of the third kind, Π(n, m). You need it for some arc lengths and orbits, where a second number `n` is part of the problem.

- **Call:** `ellippi(n: float, m: float) -> float` _f32 form: `ellippi_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `float` | none | characteristic | finite, less than 1 |
  | `m` | `float` | none | parameter, m = k² | finite, m ≤ 1 |
- **Result:** `float`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite; `n` is 1 or more, or `m` is 1 or more. Fix: Give finite numbers; Give `n` less than 1 and `m` less than 1. `NoConvergenceError` (an `ArithmeticError`): an iteration did not settle (rare). Fix: Change the input a little.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.ellippi(0.2, 0.5))
```
```text
2.0929565827318752
```
- **Method:** Carlson symmetric integrals `carlson_rf` and `carlson_rj`.
### `ellipf`
**In plain words:** Gives the incomplete elliptic integral of the first kind, F(phi, m). It is the part of K up to the angle `phi`. You need it for the time of a pendulum swing up to a given angle.

- **Call:** `ellipf(phi: float, m: float) -> float` _f32 form: `ellipf_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `phi` | `float` | radian | amplitude angle | finite |
  | `m` | `float` | none | parameter, m = k² | finite, m ≤ 1 |
- **Result:** `float`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite; `m` is more than 1. Fix: Give finite numbers; Give `m` that is 1 or less. `NoValueError` (an `ArithmeticError`): the path from 0 to `phi` crosses a point where F is infinite (at `m` = 1). Fix: Use a smaller `phi` or a smaller `m`. `NoConvergenceError` (an `ArithmeticError`): an iteration did not settle (rare). Fix: Change the input a little.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.ellipf(0.3, 0.5))
```
```text
0.3022546685750176
```
- **Method:** Carlson symmetric integral `carlson_rf`.
### `ellipe_incomplete`
**In plain words:** Gives the incomplete elliptic integral of the second kind, E(phi, m). It is the arc length of an ellipse up to the angle `phi`.

- **Call:** `ellipe_incomplete(phi: float, m: float) -> float` _f32 form: `ellipe_incomplete_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `phi` | `float` | radian | amplitude angle | finite |
  | `m` | `float` | none | parameter, m = k² | finite, m ≤ 1 |
- **Result:** `float`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite; `m` is more than 1. Fix: Give finite numbers; Give `m` that is 1 or less. `NoConvergenceError` (an `ArithmeticError`): an iteration did not settle (rare). Fix: Change the input a little.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.ellipe_incomplete(0.3, 0.5))
```
```text
0.2977753719531602
```
- **Method:** Carlson symmetric integrals `carlson_rf` and `carlson_rd`.
### `ellippi_incomplete`
**In plain words:** Gives the incomplete elliptic integral of the third kind, Π(n, phi, m). It is the part of Π up to the angle `phi`.

- **Call:** `ellippi_incomplete(n: float, phi: float, m: float) -> float` _f32 form: `ellippi_incomplete_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `float` | none | characteristic | finite, less than 1 |
  | `phi` | `float` | radian | amplitude angle | finite |
  | `m` | `float` | none | parameter, m = k² | finite, m ≤ 1 |
- **Result:** `float`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite; `n` is 1 or more, or `m` is more than 1. Fix: Give finite numbers; Give `n` less than 1 and `m` of 1 or less. `NoConvergenceError` (an `ArithmeticError`): an iteration did not settle (rare). Fix: Change the input a little.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.ellippi_incomplete(0.2, 0.3, 0.5))
```
```text
0.3040655506901384
```
- **Method:** Carlson symmetric integrals `carlson_rf` and `carlson_rj`.
### `carlson_rf`
**In plain words:** Gives the Carlson symmetric integral RF(x, y, z). Carlson symmetric integrals are standard forms. Other elliptic integrals are written with them. Use it when a problem is already in this form.

- **Call:** `carlson_rf(x: float, y: float, z: float) -> float` _f32 form: `carlson_rf_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `float` | none | value | finite, 0 or more |
  | `y` | `float` | none | value | finite, 0 or more |
  | `z` | `float` | none | value | finite, 0 or more |
- **Result:** `float`, no unit. It is greater than 0.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite; an input is less than 0, or two inputs are 0. Fix: Give finite numbers; Give values of 0 or more. At most one value can be 0. `NoConvergenceError` (an `ArithmeticError`): an iteration did not settle (rare). Fix: Change the input a little.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.carlson_rf(1, 2, 3))
```
```text
0.7269459354689083
```
- **Method:** Duplication method of Carlson.
### `carlson_rd`
**In plain words:** Gives the Carlson symmetric integral RD(x, y, z). Carlson symmetric integrals are standard forms. Other elliptic integrals are written with them. It is the form that holds the second kind.

- **Call:** `carlson_rd(x: float, y: float, z: float) -> float` _f32 form: `carlson_rd_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `float` | none | value | finite, 0 or more |
  | `y` | `float` | none | value | finite, 0 or more |
  | `z` | `float` | none | value | finite, greater than 0 |
- **Result:** `float`, no unit. It is greater than 0.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite; an input is less than 0, or `x` and `y` are both 0, or `z` is 0. Fix: Give finite numbers; Give `x` and `y` of 0 or more (not both 0) and `z` greater than 0. `NoConvergenceError` (an `ArithmeticError`): an iteration did not settle (rare). Fix: Change the input a little.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.carlson_rd(1, 2, 3))
```
```text
0.29046028102899063
```
- **Method:** Duplication method of Carlson.
### `carlson_rc`
**In plain words:** Gives the Carlson degenerate integral RC(x, y). It is the simple case of RF where two inputs are equal. It is the base for the logarithm and the inverse tangent.

- **Call:** `carlson_rc(x: float, y: float) -> float` _f32 form: `carlson_rc_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `float` | none | value | finite, 0 or more |
  | `y` | `float` | none | value | finite, not 0 |
- **Result:** `float`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite; `x` is less than 0, or `y` is 0. Fix: Give finite numbers; Give `x` of 0 or more and `y` that is not 0.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.carlson_rc(1, 2))
```
```text
0.7853981633974483
```
- **Method:** Duplication method of Carlson.
### `carlson_rj`
**In plain words:** Gives the Carlson symmetric integral RJ(x, y, z, p). Carlson symmetric integrals are standard forms. Other elliptic integrals are written with them. It is the form that holds the third kind.

- **Call:** `carlson_rj(x: float, y: float, z: float, p: float) -> float` _f32 form: `carlson_rj_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `float` | none | value | finite, 0 or more |
  | `y` | `float` | none | value | finite, 0 or more |
  | `z` | `float` | none | value | finite, 0 or more |
  | `p` | `float` | none | value | finite, greater than 0 |
- **Result:** `float`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite; an input is less than 0, two of `x`, `y`, `z` are 0, or `p` is 0 or less. Fix: Give finite numbers; Give `x`, `y`, `z` of 0 or more (at most one is 0) and `p` greater than 0. `NoConvergenceError` (an `ArithmeticError`): an iteration did not settle (rare). Fix: Change the input a little.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.carlson_rj(1, 2, 3, 4))
```
```text
0.2398480997495677
```
- **Method:** Duplication method of Carlson.
### `carlson_rg`
**In plain words:** Gives the Carlson symmetric integral RG(x, y, z). Carlson symmetric integrals are standard forms. Other elliptic integrals are written with them. It is the base for the surface area of an ellipsoid.

- **Call:** `carlson_rg(x: float, y: float, z: float) -> float` _f32 form: `carlson_rg_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `float` | none | value | finite, 0 or more |
  | `y` | `float` | none | value | finite, 0 or more |
  | `z` | `float` | none | value | finite, 0 or more |
- **Result:** `float`, no unit. It is 0 or more.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite; an input is less than 0. Fix: Give finite numbers; Give values of 0 or more. `NoConvergenceError` (an `ArithmeticError`): an iteration did not settle (rare). Fix: Change the input a little.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.carlson_rg(1, 2, 3))
```
```text
1.4018470999908952
```
- **Method:** A combination of RF and RD.
### `jacobi_sn_cn_dn`
**In plain words:** Gives the three Jacobi values for one input, in one call. You need it when you want more than one of sn, cn and dn, because it costs less than three calls.

- **Call:** `jacobi_sn_cn_dn(u: float, m: float) -> SnCnDn` _f32 form: `jacobi_sn_cn_dn_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | `float` | none | argument of the Jacobi function | finite |
  | `m` | `float` | none | parameter, m = k² | finite, 0 ≤ m ≤ 1 |
- **Result:** An `SnCnDn` object with the float fields `sn`, `cn` and `dn` (no unit). Fields `sn`, `cn`, `dn`: `float`. The Jacobi values sn(u, m), cn(u, m) and dn(u, m). No unit. The object is frozen: you cannot change a field.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite; `m` is less than 0 or more than 1. Fix: Give finite numbers; Give `m` from 0 to 1, or use the `_any_m` form. `NoConvergenceError` (an `ArithmeticError`): an iteration did not settle (rare). Fix: Change the input a little.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.jacobi_sn_cn_dn(0.3, 0.5))
```
```text
SnCnDn(sn=0.2934127331684554, cn=0.9559858618277871, dn=0.9782405041743613)
```
- **Method:** Descending Landen transformation (the AGM scale).
### `jacobi_sn`
**In plain words:** Tells you the sine-like Jacobi value. You need it when you track the position of a swinging pendulum.

- **Call:** `jacobi_sn(u: float, m: float) -> float` _f32 form: `jacobi_sn_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | `float` | none | argument of the Jacobi function | finite |
  | `m` | `float` | none | parameter, m = k² | finite, 0 ≤ m ≤ 1 |
- **Result:** `float`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite; `m` is less than 0 or more than 1. Fix: Give finite numbers; Give `m` from 0 to 1, or use the `_any_m` form. `NoConvergenceError` (an `ArithmeticError`): an iteration did not settle (rare). Fix: Change the input a little.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.jacobi_sn(0.3, 0.5))
```
```text
0.2934127331684554
```
- **Method:** Descending Landen transformation (the AGM scale).
### `jacobi_cn`
**In plain words:** Tells you the cosine-like Jacobi value. You need it when you want the other part of the swing, next to sn.

- **Call:** `jacobi_cn(u: float, m: float) -> float` _f32 form: `jacobi_cn_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | `float` | none | argument of the Jacobi function | finite |
  | `m` | `float` | none | parameter, m = k² | finite, 0 ≤ m ≤ 1 |
- **Result:** `float`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite; `m` is less than 0 or more than 1. Fix: Give finite numbers; Give `m` from 0 to 1, or use the `_any_m` form. `NoConvergenceError` (an `ArithmeticError`): an iteration did not settle (rare). Fix: Change the input a little.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.jacobi_cn(0.3, 0.5))
```
```text
0.9559858618277871
```
- **Method:** Descending Landen transformation (the AGM scale).
### `jacobi_dn`
**In plain words:** Tells you the third Jacobi value, dn. You need it when a formula asks for the rate of change of the angle.

- **Call:** `jacobi_dn(u: float, m: float) -> float` _f32 form: `jacobi_dn_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | `float` | none | argument of the Jacobi function | finite |
  | `m` | `float` | none | parameter, m = k² | finite, 0 ≤ m ≤ 1 |
- **Result:** `float`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite; `m` is less than 0 or more than 1. Fix: Give finite numbers; Give `m` from 0 to 1, or use the `_any_m` form. `NoConvergenceError` (an `ArithmeticError`): an iteration did not settle (rare). Fix: Change the input a little.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.jacobi_dn(0.3, 0.5))
```
```text
0.9782405041743613
```
- **Method:** Descending Landen transformation (the AGM scale).
### `jacobi_sn_cn_dn_any_m`
**In plain words:** Gives sn, cn and dn together for any real `m`. The Jacobi functions sn, cn and dn are like sine, cosine and one more function, but for an ellipse. Use it when `m` can be below 0 or above 1.

- **Call:** `jacobi_sn_cn_dn_any_m(u: float, m: float) -> SnCnDn` _f32 form: `jacobi_sn_cn_dn_any_m_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | `float` | none | argument of the Jacobi function | finite |
  | `m` | `float` | none | parameter, m = k² | finite, any real value |
- **Result:** An `SnCnDn` object with the float fields `sn`, `cn` and `dn` (no unit).
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite. Fix: Give finite numbers. `NoConvergenceError` (an `ArithmeticError`): an iteration did not settle (rare). Fix: Change the input a little.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.jacobi_sn_cn_dn_any_m(0.3, 1.5))
```
```text
SnCnDn(sn=0.28921985591153093, cn=0.9572626990259848, dn=0.9351619177552997)
```
- **Method:** The transformations of `m` that bring `m` into the range 0 to 1, then the Landen transformation.
### `jacobi_sn_any_m`
**In plain words:** Gives the Jacobi function sn for any real `m`. Use it when `m` can be below 0 or above 1.

- **Call:** `jacobi_sn_any_m(u: float, m: float) -> float` _f32 form: `jacobi_sn_any_m_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | `float` | none | argument of the Jacobi function | finite |
  | `m` | `float` | none | parameter, m = k² | finite, any real value |
- **Result:** `float`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite. Fix: Give finite numbers. `NoConvergenceError` (an `ArithmeticError`): an iteration did not settle (rare). Fix: Change the input a little.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.jacobi_sn_any_m(0.3, 1.5))
```
```text
0.28921985591153093
```
- **Method:** The transformations of `m` that bring `m` into the range 0 to 1, then the Landen transformation.
### `jacobi_cn_any_m`
**In plain words:** Gives the Jacobi function cn for any real `m`. Use it when `m` can be below 0 or above 1.

- **Call:** `jacobi_cn_any_m(u: float, m: float) -> float` _f32 form: `jacobi_cn_any_m_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | `float` | none | argument of the Jacobi function | finite |
  | `m` | `float` | none | parameter, m = k² | finite, any real value |
- **Result:** `float`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite. Fix: Give finite numbers. `NoConvergenceError` (an `ArithmeticError`): an iteration did not settle (rare). Fix: Change the input a little.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.jacobi_cn_any_m(0.3, 1.5))
```
```text
0.9572626990259848
```
- **Method:** The transformations of `m` that bring `m` into the range 0 to 1, then the Landen transformation.
### `jacobi_dn_any_m`
**In plain words:** Gives the Jacobi function dn for any real `m`. Use it when `m` can be below 0 or above 1.

- **Call:** `jacobi_dn_any_m(u: float, m: float) -> float` _f32 form: `jacobi_dn_any_m_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | `float` | none | argument of the Jacobi function | finite |
  | `m` | `float` | none | parameter, m = k² | finite, any real value |
- **Result:** `float`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite. Fix: Give finite numbers. `NoConvergenceError` (an `ArithmeticError`): an iteration did not settle (rare). Fix: Change the input a little.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.jacobi_dn_any_m(0.3, 1.5))
```
```text
0.9351619177552997
```
- **Method:** The transformations of `m` that bring `m` into the range 0 to 1, then the Landen transformation.
### `jacobi_am`
**In plain words:** Tells you the angle of the swing, in radians, that matches the input `u`. You need it when you want an angle and not a position.

- **Call:** `jacobi_am(u: float, m: float) -> float` _f32 form: `jacobi_am_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | `float` | none | argument of the Jacobi function | finite |
  | `m` | `float` | none | parameter, m = k² | finite, 0 ≤ m ≤ 1 |
- **Result:** `float`, in radians.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite; `m` is less than 0 or more than 1. Fix: Give finite numbers; Give `m` from 0 to 1, or use the `_any_m` form. `NoConvergenceError` (an `ArithmeticError`): an iteration did not settle (rare). Fix: Change the input a little.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.jacobi_am(0.3, 0.5))
```
```text
0.2977947491298303
```
- **Method:** Descending Landen transformation (the AGM scale).
### `jacobi_arcsn`
**In plain words:** Gives the inverse of sn: the number `u` for which sn(u, m) is `x`. You need it when you know the value of sn and want the argument.

- **Call:** `jacobi_arcsn(x: float, m: float) -> float` _f32 form: `jacobi_arcsn_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `float` | none | value of sn | finite, -1 ≤ x ≤ 1 |
  | `m` | `float` | none | parameter, m = k² | finite, 0 ≤ m ≤ 1 |
- **Result:** `float`, no unit. It is the argument `u`.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite; `x` is outside its limits, or `m` is not from 0 to 1. Fix: Give finite numbers; Give `x` and `m` inside the limits. `NoConvergenceError` (an `ArithmeticError`): an iteration did not settle (rare). Fix: Change the input a little.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.jacobi_arcsn(0.5, 0.5))
```
```text
0.5356227328054033
```
- **Method:** The inverse is a Carlson integral (`carlson_rf`).
### `jacobi_arccn`
**In plain words:** Gives the inverse of cn: the number `u` for which cn(u, m) is `x`. You need it when you know the value of cn and want the argument.

- **Call:** `jacobi_arccn(x: float, m: float) -> float` _f32 form: `jacobi_arccn_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `float` | none | value of cn | finite, -1 ≤ x ≤ 1 |
  | `m` | `float` | none | parameter, m = k² | finite, 0 ≤ m ≤ 1 |
- **Result:** `float`, no unit. It is the argument `u`.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite; `x` is outside its limits, or `m` is not from 0 to 1. Fix: Give finite numbers; Give `x` and `m` inside the limits. `NoConvergenceError` (an `ArithmeticError`): an iteration did not settle (rare). Fix: Change the input a little.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.jacobi_arccn(0.5, 0.5))
```
```text
1.1424290580457772
```
- **Method:** The inverse is a Carlson integral (`carlson_rf`).
### `jacobi_arcdn`
**In plain words:** Gives the inverse of dn: the number `u` for which dn(u, m) is `x`. You need it when you know the value of dn and want the argument.

- **Call:** `jacobi_arcdn(x: float, m: float) -> float` _f32 form: `jacobi_arcdn_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `float` | none | value of dn | finite, sqrt(1 - m) ≤ x ≤ 1 |
  | `m` | `float` | none | parameter, m = k² | finite, 0 ≤ m ≤ 1 |
- **Result:** `float`, no unit. It is the argument `u`.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite; `x` is outside its limits, or `m` is not from 0 to 1. Fix: Give finite numbers; Give `x` and `m` inside the limits. `NoConvergenceError` (an `ArithmeticError`): an iteration did not settle (rare). Fix: Change the input a little.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.jacobi_arcdn(0.9, 0.5))
```
```text
0.6887927923955088
```
- **Method:** The inverse is a Carlson integral (`carlson_rf`).
### `jacobi_epsilon`
**In plain words:** Gives the Jacobi epsilon function E(am(u, m), m). It is the arc length of an ellipse for the argument `u`. You need it when you work with the argument `u` instead of the angle.

- **Call:** `jacobi_epsilon(u: float, m: float) -> float` _f32 form: `jacobi_epsilon_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | `float` | none | argument of the Jacobi function | finite |
  | `m` | `float` | none | parameter, m = k² | finite, 0 ≤ m ≤ 1 |
- **Result:** `float`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite; `m` is less than 0 or more than 1. Fix: Give finite numbers; Give `m` from 0 to 1, or use the `_any_m` form. `NoConvergenceError` (an `ArithmeticError`): an iteration did not settle (rare). Fix: Change the input a little.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.jacobi_epsilon(0.3, 0.5))
```
```text
0.29561845563432537
```
- **Method:** The incomplete integral `ellipe_incomplete` at the amplitude `jacobi_am(u, m)`.
### `jacobi_zeta`
**In plain words:** Gives the Jacobi zeta function Z(u, m). It is the Jacobi epsilon function minus the straight part `E(m) / K(m) * u`. You need it in theta function work and in the study of pendulum motion.

- **Call:** `jacobi_zeta(u: float, m: float) -> float` _f32 form: `jacobi_zeta_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | `float` | none | argument of the Jacobi function | finite |
  | `m` | `float` | none | parameter, m = k² | finite, 0 ≤ m ≤ 1 |
- **Result:** `float`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite; `m` is less than 0 or more than 1. Fix: Give finite numbers; Give `m` from 0 to 1, or use the `_any_m` form. `NoConvergenceError` (an `ArithmeticError`): an iteration did not settle (rare). Fix: Change the input a little.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.jacobi_zeta(0.3, 0.5))
```
```text
0.07707646847765584
```
- **Method:** The formula Z = epsilon(u) - E / K * u, with the complete integrals K and E.
### `jacobi_sn_cn_dn_complex`
**In plain words:** Gives the three Jacobi values for a complex input, in one call. You need it when your input has two parts, for example in a wave problem.

- **Call:** `jacobi_sn_cn_dn_complex(z: complex, m: float) -> SnCnDnComplex` _f32 form: `jacobi_sn_cn_dn_complex_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | `complex` | none | argument | finite (a real value is also accepted) |
  | `m` | `float` | none | parameter, m = k² | finite, 0 ≤ m ≤ 1 |
- **Result:** An `SnCnDnComplex` object with the complex fields `sn`, `cn` and `dn` (no unit). Fields `sn`, `cn`, `dn`: `complex`. The complex Jacobi values. No unit. The object is frozen: you cannot change a field.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite; `m` is less than 0 or more than 1. Fix: Give finite numbers; Give `m` from 0 to 1, or use the `_any_m` form. `NoConvergenceError` (an `ArithmeticError`): an iteration did not settle (rare). Fix: Change the input a little.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.jacobi_sn_cn_dn_complex(0.3 + 0.1j, 0.5))
```
```text
SnCnDnComplex(sn=(0.29549562044953126+0.09371230856152579j), cn=(0.9603623087398087-0.0288345101740644j), dn=(0.9802712214093009-0.014124446457958238j))
```
- **Method:** Descending Landen transformation for complex arguments.
### `jacobi_sn_complex`
**In plain words:** Tells you the sine-like Jacobi value for a complex input. You need it when the input is a complex number and you want only sn.

- **Call:** `jacobi_sn_complex(z: complex, m: float) -> complex` _f32 form: `jacobi_sn_complex_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | `complex` | none | argument | finite (a real value is also accepted) |
  | `m` | `float` | none | parameter, m = k² | finite, 0 ≤ m ≤ 1 |
- **Result:** `complex`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite; `m` is less than 0 or more than 1. Fix: Give finite numbers; Give `m` from 0 to 1, or use the `_any_m` form. `NoConvergenceError` (an `ArithmeticError`): an iteration did not settle (rare). Fix: Change the input a little.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.jacobi_sn_complex(0.3 + 0.1j, 0.5))
```
```text
(0.29549562044953126+0.09371230856152579j)
```
- **Method:** Descending Landen transformation for complex arguments.
### `jacobi_cn_complex`
**In plain words:** Tells you the cosine-like Jacobi value for a complex input. You need it when the input is a complex number and you want only cn.

- **Call:** `jacobi_cn_complex(z: complex, m: float) -> complex` _f32 form: `jacobi_cn_complex_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | `complex` | none | argument | finite (a real value is also accepted) |
  | `m` | `float` | none | parameter, m = k² | finite, 0 ≤ m ≤ 1 |
- **Result:** `complex`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite; `m` is less than 0 or more than 1. Fix: Give finite numbers; Give `m` from 0 to 1, or use the `_any_m` form. `NoConvergenceError` (an `ArithmeticError`): an iteration did not settle (rare). Fix: Change the input a little.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.jacobi_cn_complex(0.3 + 0.1j, 0.5))
```
```text
(0.9603623087398087-0.0288345101740644j)
```
- **Method:** Descending Landen transformation for complex arguments.
### `jacobi_dn_complex`
**In plain words:** Tells you the third Jacobi value for a complex input. You need it when the input is a complex number and you want only dn.

- **Call:** `jacobi_dn_complex(z: complex, m: float) -> complex` _f32 form: `jacobi_dn_complex_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | `complex` | none | argument | finite (a real value is also accepted) |
  | `m` | `float` | none | parameter, m = k² | finite, 0 ≤ m ≤ 1 |
- **Result:** `complex`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite; `m` is less than 0 or more than 1. Fix: Give finite numbers; Give `m` from 0 to 1, or use the `_any_m` form. `NoConvergenceError` (an `ArithmeticError`): an iteration did not settle (rare). Fix: Change the input a little.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.jacobi_dn_complex(0.3 + 0.1j, 0.5))
```
```text
(0.9802712214093009-0.014124446457958238j)
```
- **Method:** Descending Landen transformation for complex arguments.
### `nome`
**In plain words:** Turns the parameter `m` into the nome `q`. You need it when you know `m` and must call a theta function.

- **Call:** `nome(m: float) -> float` _f32 form: `nome_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | `float` | none | parameter, m = k² | finite, 0 ≤ m ≤ 1 |
- **Result:** `float`, no unit. It is from 0 to 1.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite; `m` is less than 0 or more than 1. Fix: Give finite numbers; Give `m` from 0 to 1, or use the `_any_m` form.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.nome(0.5))
```
```text
0.04321391826377225
```
- **Method:** Arithmetic-geometric mean (AGM): q = exp(-pi * K'(m) / K(m)).
### `parameter_from_nome`
**In plain words:** Turns the nome `q` back into the parameter `m`. You need it when you know `q` and must call a Jacobi function.

- **Call:** `parameter_from_nome(q: float) -> float` _f32 form: `parameter_from_nome_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | `float` | none | nome | finite, 0 ≤ q ≤ 1 |
- **Result:** `float`, no unit. It is from 0 to 1.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite; `q` is less than 0 or more than 1. Fix: Give finite numbers; Give `q` from 0 to 1.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.parameter_from_nome(0.1))
```
```text
0.8024032982175765
```
- **Method:** The ratio of theta functions, m = (theta2 / theta3) to the power 4.
### `ellipk_batch`
**In plain words:** Runs `ellipk` for each number of a table in one call. You need it when a loop in Python costs more than the formula.

- **Call:** `ellipk_batch(inputs: Buffer, output: Buffer) -> None`
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `inputs` | buffer of `float` | none | one `m` for each row | one-dimensional, native doubles |
  | `output` | writable buffer of `float` | none | one result for each row | same length as `inputs` |
- **Result:** `None`. Each element of `output` has the bits of `ellipk` for the same row. A row with an invalid input gets NaN.
- **Errors:** `ValueError`: the two lengths differ. `TypeError`: a buffer is not a one-dimensional buffer of doubles, or `output` is read-only. The error of `ellipk` for the first invalid row (its `index` is set); the other rows are still written. Fix: Give two buffers of the same length; Give valid numbers.
- **Example:**
```python
from array import array

import pyrmathellipticmodular as em

out = array("d", [0.0])
em.ellipk_batch(array("d", [0.5]), out)
print(out[0])
```
```text
1.8540746773013717
```
- **Method:** The same as `ellipk`, for each element.
### `ellipe_batch`
**In plain words:** Runs `ellipe` for each number of a table in one call. You need it when a loop in Python costs more than the formula.

- **Call:** `ellipe_batch(inputs: Buffer, output: Buffer) -> None`
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `inputs` | buffer of `float` | none | one `m` for each row | one-dimensional, native doubles |
  | `output` | writable buffer of `float` | none | one result for each row | same length as `inputs` |
- **Result:** `None`. Each element of `output` has the bits of `ellipe` for the same row. A row with an invalid input gets NaN.
- **Errors:** `ValueError`: the two lengths differ. `TypeError`: a buffer is not a one-dimensional buffer of doubles, or `output` is read-only. The error of `ellipe` for the first invalid row (its `index` is set); the other rows are still written. Fix: Give two buffers of the same length; Give valid numbers.
- **Example:**
```python
from array import array

import pyrmathellipticmodular as em

out = array("d", [0.0])
em.ellipe_batch(array("d", [0.5]), out)
print(out[0])
```
```text
1.3506438810476753
```
- **Method:** The same as `ellipe`, for each element.
### `nome_batch`
**In plain words:** Runs `nome` for each number of a table in one call. You need it when a loop in Python costs more than the formula.

- **Call:** `nome_batch(inputs: Buffer, output: Buffer) -> None`
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `inputs` | buffer of `float` | none | one `m` for each row | one-dimensional, native doubles |
  | `output` | writable buffer of `float` | none | one result for each row | same length as `inputs` |
- **Result:** `None`. Each element of `output` has the bits of `nome` for the same row. A row with an invalid input gets NaN.
- **Errors:** `ValueError`: the two lengths differ. `TypeError`: a buffer is not a one-dimensional buffer of doubles, or `output` is read-only. The error of `nome` for the first invalid row (its `index` is set); the other rows are still written. Fix: Give two buffers of the same length; Give valid numbers.
- **Example:**
```python
from array import array

import pyrmathellipticmodular as em

out = array("d", [0.0])
em.nome_batch(array("d", [0.5]), out)
print(out[0])
```
```text
0.04321391826377225
```
- **Method:** The same as `nome`, for each element.
### `parameter_from_nome_batch`
**In plain words:** Runs `parameter_from_nome` for each number of a table in one call. You need it when a loop in Python costs more than the formula.

- **Call:** `parameter_from_nome_batch(inputs: Buffer, output: Buffer) -> None`
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `inputs` | buffer of `float` | none | one `q` for each row | one-dimensional, native doubles |
  | `output` | writable buffer of `float` | none | one result for each row | same length as `inputs` |
- **Result:** `None`. Each element of `output` has the bits of `parameter_from_nome` for the same row. A row with an invalid input gets NaN.
- **Errors:** `ValueError`: the two lengths differ. `TypeError`: a buffer is not a one-dimensional buffer of doubles, or `output` is read-only. The error of `parameter_from_nome` for the first invalid row (its `index` is set); the other rows are still written. Fix: Give two buffers of the same length; Give valid numbers.
- **Example:**
```python
from array import array

import pyrmathellipticmodular as em

out = array("d", [0.0])
em.parameter_from_nome_batch(array("d", [0.04321391826377225]), out)
print(out[0])
```
```text
0.49999999999999967
```
- **Method:** The same as `parameter_from_nome`, for each element.
### `theta1`
**In plain words:** Tells you the value of the theta function number 1 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 1.

- **Call:** `theta1(z: complex, q: complex) -> complex` _f32 form: `theta1_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | `complex` | none | argument | finite (a real value is also accepted) |
  | `q` | `complex` | none | nome | finite, abs(q) ≤ 0.6 |
- **Result:** `complex`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite. Fix: Give finite numbers. `UnsupportedError` (a `ValueError`): `abs(q)` is more than 0.6. Fix: Give `q` with `abs(q)` of 0.6 or less.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.theta1(0.3, 0.1))
```
```text
(0.3235576292849178+0j)
```
- **Method:** A q-series (a sum of powers of `q`).
### `theta2`
**In plain words:** Tells you the value of the theta function number 2 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 2.

- **Call:** `theta2(z: complex, q: complex) -> complex` _f32 form: `theta2_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | `complex` | none | argument | finite (a real value is also accepted) |
  | `q` | `complex` | none | nome | finite, abs(q) ≤ 0.6 |
- **Result:** `complex`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite. Fix: Give finite numbers. `UnsupportedError` (a `ValueError`): `abs(q)` is more than 0.6. Fix: Give `q` with `abs(q)` of 0.6 or less.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.theta2(0.3, 0.1))
```
```text
(1.0814415936176902+0j)
```
- **Method:** A q-series (a sum of powers of `q`).
### `theta3`
**In plain words:** Tells you the value of the theta function number 3 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 3.

- **Call:** `theta3(z: complex, q: complex) -> complex` _f32 form: `theta3_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | `complex` | none | argument | finite (a real value is also accepted) |
  | `q` | `complex` | none | nome | finite, abs(q) ≤ 0.6 |
- **Result:** `complex`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite. Fix: Give finite numbers. `UnsupportedError` (a `ValueError`): `abs(q)` is more than 0.6. Fix: Give `q` with `abs(q)` of 0.6 or less.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.theta3(0.3, 0.1))
```
```text
(1.1651395940784266+0j)
```
- **Method:** A q-series (a sum of powers of `q`).
### `theta4`
**In plain words:** Tells you the value of the theta function number 4 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 4.

- **Call:** `theta4(z: complex, q: complex) -> complex` _f32 form: `theta4_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | `complex` | none | argument | finite (a real value is also accepted) |
  | `q` | `complex` | none | nome | finite, abs(q) ≤ 0.6 |
- **Result:** `complex`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite. Fix: Give finite numbers. `UnsupportedError` (a `ValueError`): `abs(q)` is more than 0.6. Fix: Give `q` with `abs(q)` of 0.6 or less.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.theta4(0.3, 0.1))
```
```text
(0.8350053490233637+0j)
```
- **Method:** A q-series (a sum of powers of `q`).
### `theta1_prime`
**In plain words:** Gives the derivative of theta1 with respect to `z`. You need it for the slope of theta1, and for the formulas that join theta functions to elliptic integrals.

- **Call:** `theta1_prime(z: complex, q: complex) -> complex` _f32 form: `theta1_prime_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | `complex` | none | argument | finite (a real value is also accepted) |
  | `q` | `complex` | none | nome | finite, abs(q) ≤ 0.6 |
- **Result:** `complex`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite. Fix: Give finite numbers. `UnsupportedError` (a `ValueError`): `abs(q)` is more than 0.6. Fix: Give `q` with `abs(q)` of 0.6 or less.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.theta1_prime(0.3, 0.1))
```
```text
(1.053477353985138+0j)
```
- **Method:** The term-by-term derivative of the q-series.
### `theta2_prime`
**In plain words:** Gives the derivative of theta2 with respect to `z`. You need it for the slope of theta2, and for the formulas that join theta functions to elliptic integrals.

- **Call:** `theta2_prime(z: complex, q: complex) -> complex` _f32 form: `theta2_prime_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | `complex` | none | argument | finite (a real value is also accepted) |
  | `q` | `complex` | none | nome | finite, abs(q) ≤ 0.6 |
- **Result:** `complex`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite. Fix: Give finite numbers. `UnsupportedError` (a `ValueError`): `abs(q)` is more than 0.6. Fix: Give `q` with `abs(q)` of 0.6 or less.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.theta2_prime(0.3, 0.1))
```
```text
(-0.35880188414728004+0j)
```
- **Method:** The term-by-term derivative of the q-series.
### `theta3_prime`
**In plain words:** Gives the derivative of theta3 with respect to `z`. You need it for the slope of theta3, and for the formulas that join theta functions to elliptic integrals.

- **Call:** `theta3_prime(z: complex, q: complex) -> complex` _f32 form: `theta3_prime_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | `complex` | none | argument | finite (a real value is also accepted) |
  | `q` | `complex` | none | nome | finite, abs(q) ≤ 0.6 |
- **Result:** `complex`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite. Fix: Give finite numbers. `UnsupportedError` (a `ValueError`): `abs(q)` is more than 0.6. Fix: Give `q` with `abs(q)` of 0.6 or less.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.theta3_prime(0.3, 0.1))
```
```text
(-0.2266026323129606+0j)
```
- **Method:** The term-by-term derivative of the q-series.
### `theta4_prime`
**In plain words:** Gives the derivative of theta4 with respect to `z`. You need it for the slope of theta4, and for the formulas that join theta functions to elliptic integrals.

- **Call:** `theta4_prime(z: complex, q: complex) -> complex` _f32 form: `theta4_prime_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | `complex` | none | argument | finite (a real value is also accepted) |
  | `q` | `complex` | none | nome | finite, abs(q) ≤ 0.6 |
- **Result:** `complex`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite. Fix: Give finite numbers. `UnsupportedError` (a `ValueError`): `abs(q)` is more than 0.6. Fix: Give `q` with `abs(q)` of 0.6 or less.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.theta4_prime(0.3, 0.1))
```
```text
(0.22511136977541088+0j)
```
- **Method:** The term-by-term derivative of the q-series.
### `theta_tau`
**In plain words:** Gives all four theta functions for `z` and `tau` in one call. `tau` can be any point in the upper half-plane. You need it when you have `tau` and not the nome `q`.

- **Call:** `theta_tau(z: complex, tau: complex) -> Theta` _f32 form: `theta_tau_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | `complex` | none | argument | finite (a real value is also accepted) |
  | `tau` | `complex` | none | period ratio | finite, imaginary part greater than 0 |
- **Result:** A `Theta` object with the complex fields `theta1`, `theta2`, `theta3` and `theta4` (no unit). Fields `theta1`, `theta2`, `theta3`, `theta4`: `complex`. The four theta values. No unit. The object is frozen: you cannot change a field.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite; the imaginary part of `tau` is 0 or less. Fix: Give finite numbers; Give `tau` in the upper half-plane.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.theta_tau(0.3, 1j))
```
```text
Theta(theta1=(0.26814395627640497+0j), theta2=(0.8722071860195225+0j), theta3=(1.0713344989366258+0j), theta4=(0.9286705557255553+0j))
```
- **Method:** It moves `tau` into the fundamental domain with the modular transformation, then it sums the q-series with q = exp(i * pi * tau).
### `dedekind_eta`
**In plain words:** Tells you the Dedekind eta value at `tau`. You need it when a number problem or a string model asks for eta.

- **Call:** `dedekind_eta(tau: complex) -> complex` _f32 form: `dedekind_eta_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tau` | `complex` | none | period ratio | finite, imaginary part greater than 0 |
- **Result:** `complex`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite; the imaginary part of `tau` is 0 or less. Fix: Give finite numbers; Give `tau` in the upper half-plane. `NoValueError` (an `ArithmeticError`): the result is not a finite number. Fix: Move the input away from the extreme value.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.dedekind_eta(1j))
```
```text
(0.7682254223260566+0j)
```
- **Method:** It moves `tau` to the fundamental domain, sums a product, and puts back the root of unity.
### `eisenstein_e4`
**In plain words:** Tells you the Eisenstein series E4 at `tau`. You need it when you build the j-invariant or the shape of a lattice.

- **Call:** `eisenstein_e4(tau: complex) -> complex` _f32 form: `eisenstein_e4_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tau` | `complex` | none | period ratio | finite, imaginary part greater than 0 |
- **Result:** `complex`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite; the imaginary part of `tau` is 0 or less. Fix: Give finite numbers; Give `tau` in the upper half-plane. `NoValueError` (an `ArithmeticError`): the result is not a finite number. Fix: Move the input away from the extreme value.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.eisenstein_e4(1j))
```
```text
(1.4557628922687091+0j)
```
- **Method:** It moves `tau` to the fundamental domain and sums the q-series.
### `eisenstein_e6`
**In plain words:** Tells you the Eisenstein series E6 at `tau`. You need it next to E4 for the shape of a lattice.

- **Call:** `eisenstein_e6(tau: complex) -> complex` _f32 form: `eisenstein_e6_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tau` | `complex` | none | period ratio | finite, imaginary part greater than 0 |
- **Result:** `complex`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite; the imaginary part of `tau` is 0 or less. Fix: Give finite numbers; Give `tau` in the upper half-plane. `NoValueError` (an `ArithmeticError`): the result is not a finite number. Fix: Move the input away from the extreme value.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.eisenstein_e6(1j))
```
```text
(-3.358796536299397e-16+0j)
```
- **Method:** It moves `tau` to the fundamental domain and sums the q-series.
### `modular_discriminant`
**In plain words:** Tells you the modular discriminant at `tau`. It is zero nowhere in the upper half plane, so you can divide by it.

- **Call:** `modular_discriminant(tau: complex) -> complex` _f32 form: `modular_discriminant_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tau` | `complex` | none | period ratio | finite, imaginary part greater than 0 |
- **Result:** `complex`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite; the imaginary part of `tau` is 0 or less. Fix: Give finite numbers; Give `tau` in the upper half-plane. `NoValueError` (an `ArithmeticError`): the result is not a finite number. Fix: Move the input away from the extreme value.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.modular_discriminant(1j))
```
```text
(0.0017853698506421476+0j)
```
- **Method:** It moves `tau` to the fundamental domain and uses the q-product.
### `klein_j`
**In plain words:** Tells you the Klein j-invariant at `tau`. You need it to know if two lattices have the same shape: equal shapes give equal j.

- **Call:** `klein_j(tau: complex) -> complex` _f32 form: `klein_j_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tau` | `complex` | none | period ratio | finite, imaginary part greater than 0 |
- **Result:** `complex`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite; the imaginary part of `tau` is 0 or less. Fix: Give finite numbers; Give `tau` in the upper half-plane. `NoValueError` (an `ArithmeticError`): the result is not a finite number. Fix: Move the input away from the extreme value.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.klein_j(1j))
```
```text
(1728.0000000000036+0j)
```
- **Method:** It joins E4 and the discriminant in the ratio E4 cubed over the discriminant.
### `eisenstein_e2`
**In plain words:** Gives the Eisenstein series E2 of `tau`. It is the weight 2 series. It does not follow the modular rule exactly: it has an extra term. You need it for derivatives of modular functions.

- **Call:** `eisenstein_e2(tau: complex) -> complex` _f32 form: `eisenstein_e2_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tau` | `complex` | none | period ratio | finite, imaginary part greater than 0 |
- **Result:** `complex`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite; the imaginary part of `tau` is 0 or less. Fix: Give finite numbers; Give `tau` in the upper half-plane. `NoValueError` (an `ArithmeticError`): the result is not a finite number. Fix: Move the input away from the extreme value.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.eisenstein_e2(1j))
```
```text
(0.954929658551372+0j)
```
- **Method:** It reduces `tau` with `reduce_tau`, then it sums the q-series of E2 and adds the correction term.
### `reduce_tau`
**In plain words:** Moves `tau` to the point of the same family that is easiest to use. You need it when you want the small, standard point for `tau` and the matrix that gets there.

- **Call:** `reduce_tau(tau: complex) -> Reduced` _f32 form: `reduce_tau_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tau` | `complex` | none | period ratio | finite, imaginary part greater than 0 |
- **Result:** A `Reduced` object. See its fields below.
- `tau`: `complex`, the new point in the fundamental domain.
- `a`, `b`, `c`, `d`: `int`, the whole numbers of the matrix that moved `tau`.
- `eta_root`: `int` from 0 to 23, a whole number that goes with `dedekind_eta`.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite; the imaginary part of `tau` is 0 or less. Fix: Give finite numbers; Give `tau` in the upper half-plane. `NoValueError` (an `ArithmeticError`): the result is not a finite number; `tau` is so far from the origin that the whole-number steps do not fit in the number type. Fix: Move the input away from the extreme value; Give a `tau` of smaller size.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.reduce_tau(0.3 + 0.01j))
```
```text
Reduced(tau=(0.3000000000000011+1j), a=3, b=-1, c=10, d=-3, eta_root=21)
```
- **Method:** It shifts and inverts `tau` step by step until it lies in the fundamental domain.
### `weierstrass_g2`
**In plain words:** Gives the Weierstrass invariant g2 of the lattice with the periods 1 and `tau`. You need it for the equation of an elliptic curve.

- **Call:** `weierstrass_g2(tau: complex) -> complex` _f32 form: `weierstrass_g2_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tau` | `complex` | none | period ratio | finite, imaginary part greater than 0 |
- **Result:** `complex`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite; the imaginary part of `tau` is 0 or less. Fix: Give finite numbers; Give `tau` in the upper half-plane. `NoValueError` (an `ArithmeticError`): the result is not a finite number. Fix: Move the input away from the extreme value.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.weierstrass_g2(1j))
```
```text
(189.0727201292338+0j)
```
- **Method:** It scales the Eisenstein series E4 (`eisenstein_e4`).
### `weierstrass_g3`
**In plain words:** Gives the Weierstrass invariant g3 of the lattice with the periods 1 and `tau`. You need it for the equation of an elliptic curve.

- **Call:** `weierstrass_g3(tau: complex) -> complex` _f32 form: `weierstrass_g3_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tau` | `complex` | none | period ratio | finite, imaginary part greater than 0 |
- **Result:** `complex`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite; the imaginary part of `tau` is 0 or less. Fix: Give finite numbers; Give `tau` in the upper half-plane. `NoValueError` (an `ArithmeticError`): the result is not a finite number. Fix: Move the input away from the extreme value.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.weierstrass_g3(1j))
```
```text
(-9.567735387900453e-14+0j)
```
- **Method:** It scales the Eisenstein series E6 (`eisenstein_e6`).
### `weierstrass_p`
**In plain words:** Gives the Weierstrass function p of `z` for the lattice with the periods 1 and `tau`. It repeats in two directions and has a double pole at each lattice point. You need it for elliptic curves.

- **Call:** `weierstrass_p(z: complex, tau: complex) -> complex` _f32 form: `weierstrass_p_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | `complex` | none | point in the plane | finite (a real value is also accepted) |
  | `tau` | `complex` | none | period ratio | finite, imaginary part greater than 0 |
- **Result:** `complex`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite; the imaginary part of `tau` is 0 or less. Fix: Give finite numbers; Give `tau` in the upper half-plane. `NoValueError` (an `ArithmeticError`): `z` is a lattice point (a pole); the result is not a finite number. Fix: Move `z` away from the points `a + b * tau`, where `a` and `b` are whole numbers; Move the input away from the extreme value.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.weierstrass_p(0.3, 1j))
```
```text
(11.983914315845535+0j)
```
- **Method:** It joins the theta functions of `tau` to the point `z`.
### `weierstrass_p_prime`
**In plain words:** Gives the derivative of the Weierstrass function p with respect to `z`. You need it with `weierstrass_p` for the points of an elliptic curve.

- **Call:** `weierstrass_p_prime(z: complex, tau: complex) -> complex` _f32 form: `weierstrass_p_prime_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | `complex` | none | point in the plane | finite (a real value is also accepted) |
  | `tau` | `complex` | none | period ratio | finite, imaginary part greater than 0 |
- **Result:** `complex`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite; the imaginary part of `tau` is 0 or less. Fix: Give finite numbers; Give `tau` in the upper half-plane. `NoValueError` (an `ArithmeticError`): `z` is a lattice point (a pole); the result is not a finite number. Fix: Move `z` away from the points `a + b * tau`, where `a` and `b` are whole numbers; Move the input away from the extreme value.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.weierstrass_p_prime(0.3, 1j))
```
```text
(-67.95888391909965+0j)
```
- **Method:** It joins the theta functions of `tau` to the point `z`.
### `weierstrass_zeta`
**In plain words:** Gives the Weierstrass zeta function of `z` for the lattice with the periods 1 and `tau`. It has a simple pole at each lattice point. Its negative derivative is `weierstrass_p`.

- **Call:** `weierstrass_zeta(z: complex, tau: complex) -> complex` _f32 form: `weierstrass_zeta_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | `complex` | none | point in the plane | finite (a real value is also accepted) |
  | `tau` | `complex` | none | period ratio | finite, imaginary part greater than 0 |
- **Result:** `complex`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite; the imaginary part of `tau` is 0 or less. Fix: Give finite numbers; Give `tau` in the upper half-plane. `NoValueError` (an `ArithmeticError`): `z` is a lattice point (a pole); the result is not a finite number. Fix: Move `z` away from the points `a + b * tau`, where `a` and `b` are whole numbers; Move the input away from the extreme value.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.weierstrass_zeta(0.3, 1j))
```
```text
(3.2473128360704+0j)
```
- **Method:** The logarithmic derivative of the sigma function. It uses a theta function and `eisenstein_e2`.
### `weierstrass_sigma`
**In plain words:** Gives the Weierstrass sigma function of `z` for the lattice with the periods 1 and `tau`. It is 0 at each lattice point.

- **Call:** `weierstrass_sigma(z: complex, tau: complex) -> complex` _f32 form: `weierstrass_sigma_f32`.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | `complex` | none | point in the plane | finite (a real value is also accepted) |
  | `tau` | `complex` | none | period ratio | finite, imaginary part greater than 0 |
- **Result:** `complex`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is NaN or infinite; the imaginary part of `tau` is 0 or less. Fix: Give finite numbers; Give `tau` in the upper half-plane. `NoValueError` (an `ArithmeticError`): the result is not a finite number. Fix: Move the input away from the extreme value.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.weierstrass_sigma(0.3, 1j))
```
```text
(0.29808127736905315+0j)
```
- **Method:** A theta function with an exponential factor.

### `curve_discriminant`
**In plain words:** Gives the exact discriminant `-16 (4 a^3 + 27 b^2)` of the curve.

- **Call:** `curve_discriminant(a: int, b: int) -> int` Python only; it has no `_f32` form.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `int` | none | coefficient of `x` in `y^2 = x^3 + a x + b` | whole number |
  | `b` | `int` | none | constant coefficient | whole number; the discriminant is not 0 |
- **Result:** `int`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is outside its limits. Fix: Give inputs in the limits of the table.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.curve_discriminant(1, 1))
```
```text
-496
```
- **Method:** Exact integer arithmetic over the prime field; the Rust crate does the work.
### `curve_j_invariant`
**In plain words:** Gives the j-invariant of the curve as a float.

- **Call:** `curve_j_invariant(a: int, b: int) -> float` Python only; it has no `_f32` form.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `int` | none | coefficient of `x` in `y^2 = x^3 + a x + b` | whole number |
  | `b` | `int` | none | constant coefficient | whole number; the discriminant is not 0 |
- **Result:** `float`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is outside its limits. Fix: Give inputs in the limits of the table.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.curve_j_invariant(1, 1))
```
```text
222.96774193548387
```
- **Method:** Exact integer arithmetic over the prime field; the Rust crate does the work.
### `curve_j_invariant_fraction`
**In plain words:** Gives the j-invariant as a reduced fraction `(numerator, denominator)`.

- **Call:** `curve_j_invariant_fraction(a: int, b: int) -> tuple[int, int]` Python only; it has no `_f32` form.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `int` | none | coefficient of `x` in `y^2 = x^3 + a x + b` | whole number |
  | `b` | `int` | none | constant coefficient | whole number; the discriminant is not 0 |
- **Result:** `tuple[int, int]`, the denominator is above 0.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is outside its limits. Fix: Give inputs in the limits of the table.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.curve_j_invariant_fraction(1, 1))
```
```text
(6912, 31)
```
- **Method:** Exact integer arithmetic over the prime field; the Rust crate does the work.
### `curve_is_on_curve`
**In plain words:** Tells if a point is on the curve over the field with `p` elements.

- **Call:** `curve_is_on_curve(a: int, b: int, p: int, point: tuple[int, int] | None) -> bool` Python only; it has no `_f32` form.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `int` | none | coefficient of `x` in `y^2 = x^3 + a x + b` | whole number |
  | `b` | `int` | none | constant coefficient | whole number; the discriminant is not 0 |
  | `p` | `int` | none | the prime modulus | prime, 5 or more and below 2^62 |
  | `point` | `tuple[int, int] | None` | none | `None` (the point at infinity) or `(x, y)` | whole numbers below `p` |
- **Result:** `bool`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is outside its limits. Fix: Give inputs in the limits of the table.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.curve_is_on_curve(1, 1, 101, (0, 1)))
```
```text
True
```
- **Method:** Exact integer arithmetic over the prime field; the Rust crate does the work.
### `curve_neg`
**In plain words:** Gives the negative of a point.

- **Call:** `curve_neg(a: int, b: int, p: int, point: tuple[int, int] | None) -> tuple[int, int] | None` Python only; it has no `_f32` form.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `int` | none | coefficient of `x` in `y^2 = x^3 + a x + b` | whole number |
  | `b` | `int` | none | constant coefficient | whole number; the discriminant is not 0 |
  | `p` | `int` | none | the prime modulus | prime, 5 or more and below 2^62 |
  | `point` | `tuple[int, int] | None` | none | `None` (the point at infinity) or `(x, y)` | whole numbers below `p` |
- **Result:** `tuple[int, int] | None`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is outside its limits. Fix: Give inputs in the limits of the table.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.curve_neg(1, 1, 101, (0, 1)))
```
```text
(0, 100)
```
- **Method:** Exact integer arithmetic over the prime field; the Rust crate does the work.
### `curve_double`
**In plain words:** Gives twice a point.

- **Call:** `curve_double(a: int, b: int, p: int, point: tuple[int, int] | None) -> tuple[int, int] | None` Python only; it has no `_f32` form.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `int` | none | coefficient of `x` in `y^2 = x^3 + a x + b` | whole number |
  | `b` | `int` | none | constant coefficient | whole number; the discriminant is not 0 |
  | `p` | `int` | none | the prime modulus | prime, 5 or more and below 2^62 |
  | `point` | `tuple[int, int] | None` | none | `None` (the point at infinity) or `(x, y)` | whole numbers below `p` |
- **Result:** `tuple[int, int] | None`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is outside its limits. Fix: Give inputs in the limits of the table.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.curve_double(1, 1, 101, (0, 1)))
```
```text
(76, 62)
```
- **Method:** Exact integer arithmetic over the prime field; the Rust crate does the work.
### `curve_add`
**In plain words:** Gives the sum of two points.

- **Call:** `curve_add(a: int, b: int, p: int, p1: tuple[int, int] | None, p2: tuple[int, int] | None) -> tuple[int, int] | None` Python only; it has no `_f32` form.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `int` | none | coefficient of `x` in `y^2 = x^3 + a x + b` | whole number |
  | `b` | `int` | none | constant coefficient | whole number; the discriminant is not 0 |
  | `p` | `int` | none | the prime modulus | prime, 5 or more and below 2^62 |
  | `p1` | `tuple[int, int] | None` | none | first point | as `point` above |
  | `p2` | `tuple[int, int] | None` | none | second point | as `point` above |
- **Result:** `tuple[int, int] | None`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is outside its limits. Fix: Give inputs in the limits of the table.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.curve_add(1, 1, 101, (0, 1), (0, 1)))
```
```text
(76, 62)
```
- **Method:** Exact integer arithmetic over the prime field; the Rust crate does the work.
### `curve_scalar_mul`
**In plain words:** Gives the point `k` times a point.

- **Call:** `curve_scalar_mul(a: int, b: int, p: int, point: tuple[int, int] | None, k: int) -> tuple[int, int] | None` Python only; it has no `_f32` form.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `int` | none | coefficient of `x` in `y^2 = x^3 + a x + b` | whole number |
  | `b` | `int` | none | constant coefficient | whole number; the discriminant is not 0 |
  | `p` | `int` | none | the prime modulus | prime, 5 or more and below 2^62 |
  | `point` | `tuple[int, int] | None` | none | `None` (the point at infinity) or `(x, y)` | whole numbers below `p` |
  | `k` | `int` | none | the multiplier | 0 or more, below 2^64 |
- **Result:** `tuple[int, int] | None`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is outside its limits. Fix: Give inputs in the limits of the table.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.curve_scalar_mul(1, 1, 101, (0, 1), 5))
```
```text
(74, 17)
```
- **Method:** Exact integer arithmetic over the prime field; the Rust crate does the work.
### `curve_point_count_work_len`
**In plain words:** Gives the number of work values that the point count needs. The package makes the work buffer itself.

- **Call:** `curve_point_count_work_len(p: int) -> int` Python only; it has no `_f32` form.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `int` | none | the prime modulus | prime, 5 or more and below 2^62 |
- **Result:** `int`, a count of values.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is outside its limits. Fix: Give inputs in the limits of the table.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.curve_point_count_work_len(101))
```
```text
4
```
- **Method:** Exact integer arithmetic over the prime field; the Rust crate does the work.
### `curve_is_prime`
**In plain words:** Tells if `n` is prime.

- **Call:** `curve_is_prime(n: int) -> bool` Python only; it has no `_f32` form.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `int` | none | the number to test | 0 or more, below 2^64 |
- **Result:** `bool`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is outside its limits. Fix: Give inputs in the limits of the table.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.curve_is_prime(101))
```
```text
True
```
- **Method:** Exact integer arithmetic over the prime field; the Rust crate does the work.
### `curve_point_count`
**In plain words:** Counts the points of the curve over the field with `p` elements. It uses the Legendre sum for a small `p` and baby steps and giant steps for a large `p`.

- **Call:** `curve_point_count(a: int, b: int, p: int) -> int` Python only; it has no `_f32` form.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `int` | none | coefficient of `x` in `y^2 = x^3 + a x + b` | whole number |
  | `b` | `int` | none | constant coefficient | whole number; the discriminant is not 0 |
  | `p` | `int` | none | the prime modulus | prime, 5 or more and below 2^62 |
- **Result:** `int`, a count of points (the point at infinity included).
- **Errors:** `InvalidInputError` (a `ValueError`): an input is outside its limits. Fix: Give inputs in the limits of the table.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.curve_point_count(1, 1, 101))
```
```text
105
```
- **Method:** Exact integer arithmetic over the prime field; the Rust crate does the work.
### `curve_point_count_legendre`
**In plain words:** Counts the points of the curve by the Legendre sum. Use it for a small `p`.

- **Call:** `curve_point_count_legendre(a: int, b: int, p: int) -> int` Python only; it has no `_f32` form.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `int` | none | coefficient of `x` in `y^2 = x^3 + a x + b` | whole number |
  | `b` | `int` | none | constant coefficient | whole number; the discriminant is not 0 |
  | `p` | `int` | none | the prime modulus | prime, 5 or more and below 2^62 |
- **Result:** `int`, a count of points.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is outside its limits. Fix: Give inputs in the limits of the table.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.curve_point_count_legendre(1, 1, 101))
```
```text
105
```
- **Method:** Exact integer arithmetic over the prime field; the Rust crate does the work.
### `curve_point_count_bsgs`
**In plain words:** Counts the points of the curve by baby steps and giant steps.

- **Call:** `curve_point_count_bsgs(a: int, b: int, p: int) -> int` Python only; it has no `_f32` form.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `int` | none | coefficient of `x` in `y^2 = x^3 + a x + b` | whole number |
  | `b` | `int` | none | constant coefficient | whole number; the discriminant is not 0 |
  | `p` | `int` | none | the prime modulus | prime, 5 or more and below 2^62 |
- **Result:** `int`, a count of points.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is outside its limits. Fix: Give inputs in the limits of the table.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.curve_point_count_bsgs(1, 1, 101))
```
```text
105
```
- **Method:** Exact integer arithmetic over the prime field; the Rust crate does the work.
### `frobenius_trace`
**In plain words:** Gives the Frobenius trace `p + 1 - count`. It checks the Hasse bound.

- **Call:** `frobenius_trace(p: int, count: int) -> int` Python only; it has no `_f32` form.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `int` | none | the prime modulus | prime, 5 or more and below 2^62 |
  | `count` | `int` | none | number of points of the curve | within the Hasse bound |
- **Result:** `int`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is outside its limits. Fix: Give inputs in the limits of the table.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.frobenius_trace(101, 96))
```
```text
6
```
- **Method:** Exact integer arithmetic over the prime field; the Rust crate does the work.
### `sato_tate_angle`
**In plain words:** Gives the Sato-Tate angle `acos(a_p / (2 sqrt p))`.

- **Call:** `sato_tate_angle(a_p: int, p: int) -> float` Python only; it has no `_f32` form.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a_p` | `int` | none | the Frobenius trace | `|a_p|` at most `2 sqrt p` |
  | `p` | `int` | none | the prime modulus | prime, 5 or more and below 2^62 |
- **Result:** `float`, in radians.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is outside its limits. Fix: Give inputs in the limits of the table.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.sato_tate_angle(5, 101))
```
```text
1.319397252074314
```
- **Method:** Exact integer arithmetic over the prime field; the Rust crate does the work.
### `euler_factor`
**In plain words:** Gives the Euler factor of the L-series at `s`.

- **Call:** `euler_factor(a_p: int, p: int, good: int, s: float) -> float` Python only; it has no `_f32` form.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a_p` | `int` | none | the Frobenius trace | whole number |
  | `p` | `int` | none | the prime modulus | prime, 5 or more and below 2^62 |
  | `good` | `int` | none | 1 for a good prime, 0 for a bad prime | 0 or 1 |
  | `s` | `float` | none | the point of evaluation | finite |
- **Result:** `float`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is outside its limits. Fix: Give inputs in the limits of the table.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.euler_factor(5, 101, 1, 1.0))
```
```text
1.041237113402062
```
- **Method:** Exact integer arithmetic over the prime field; the Rust crate does the work.
### `l_coefficients`
**In plain words:** Gives the L-series coefficients `a(1)` to `a(n)`. Entry `i` of `ap` and `bad` stands for `n = i + 1`.

- **Call:** `l_coefficients(ap: list[int], bad: list[bool]) -> list[int]` Python only; it has no `_f32` form.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ap` | `list[int]` | none | the traces | one entry per n |
  | `bad` | `list[bool]` | none | true at a bad prime | same length as `ap` |
- **Result:** `list[int]`, no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is outside its limits. Fix: Give inputs in the limits of the table.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.l_coefficients([0, 1, -2, 0, 1], [False] * 5))
```
```text
[1, 1, -2, -1, 1]
```
- **Method:** Exact integer arithmetic over the prime field; the Rust crate does the work.
### `l_series`
**In plain words:** Sums the L-series from its coefficients. It gives `(value, tail_bound)`.

- **Call:** `l_series(coeffs: list[int], s: float) -> tuple[float, float]` Python only; it has no `_f32` form.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `coeffs` | `list[int]` | none | the coefficients `a(1)` and on | not empty |
  | `s` | `float` | none | the point of evaluation | finite |
- **Result:** `tuple[float, float]`, the sum and a bound of the rest.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is outside its limits. Fix: Give inputs in the limits of the table.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.l_series([1, -2, -1, 2, 1], 2.0))
```
```text
(0.5538888888888889, 7.066054299905181)
```
- **Method:** Exact integer arithmetic over the prime field; the Rust crate does the work.
### `l_value_at_1`
**In plain words:** Gives the L-value at 1 from the coefficients. It gives `(value, tail_bound)`.

- **Call:** `l_value_at_1(coeffs: list[int], conductor: int, root_number: int) -> tuple[float, float]` Python only; it has no `_f32` form.
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `coeffs` | `list[int]` | none | the coefficients `a(1)` and on | not empty |
  | `conductor` | `int` | none | the conductor | 1 or more |
  | `root_number` | `int` | none | the root number | -1 or 1 |
- **Result:** `tuple[float, float]`, the value and a bound of the rest.
- **Errors:** `InvalidInputError` (a `ValueError`): an input is outside its limits. Fix: Give inputs in the limits of the table.
- **Example:**
```python
import pyrmathellipticmodular as em

print(em.l_value_at_1([1, -2, -1, 2, 1], 11, 1))
```
```text
(0.2538351590374144, 5.449372568368141e-05)
```
- **Method:** Exact integer arithmetic over the prime field; the Rust crate does the work.
## Errors
Each calculation failure raises a subclass of `EllipticModularError`. Each class is also a built-in class, so `except ValueError` or `except ArithmeticError` works.

| Class | Built-in base | Cause |
|---|---|---|
| `InvalidInputError` | `ValueError` | an input is NaN, infinite or outside the limits |
| `UnsupportedError` | `ValueError` | the input is valid but outside the domain that the package implements, for example `0.6 < abs(q) < 1` |
| `NullPointerError` | `ValueError` | a required pointer is null |
| `NoValueError` | `ArithmeticError` | a pole, or a result that is not finite |
| `NoConvergenceError` | `ArithmeticError` | an iteration did not settle |
| `PanicError` | `ArithmeticError` | the core stopped on an internal fault |
| `UnknownError` | `EllipticModularError` | an unknown failure |

A wrong argument type raises `TypeError` before the calculation.

Each error has the attributes `status`, `kind` (a `Kind` value), `kind_name`, `name`, `reason` and `position`.

```python
import pyrmathellipticmodular as em

try:
    em.carlson_rf(0.0, 0.0, 1.0)
except em.EllipticModularError as error:
    print(type(error).__name__)
    print(error.kind.name)
    print(error.reason)
    print(isinstance(error, ValueError))
```
```text
InvalidInputError
INVALID_INPUT
singular Carlson arguments
True
```

The [Python guide](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/python.md) explains how the package finds its compiled core.

## Number types

Keep the same function name. Plain `float` arguments retain the original 64-bit
calculation. An `int` or `fractions.Fraction` uses the rounded ratio form;
fractions round once to a float before the compiled calculation. Whole values
above `2**53` raise `ValueError`, including when mixed with a float. A `bool`
is refused in a real argument. Integer flags such as `good` keep their meaning.
All ratio forms in the current table are rounded, so none returns an exact
fraction. A future exact form returns `fractions.Fraction`.

```python
from fractions import Fraction
import pyrmathellipticmodular as em

print(em.ellipk(0.5))  # 1.8540746773013717
print(em.ellipk(0))  # 1.5707963267948966
print(em.ellipk(Fraction(1, 2)))  # 1.8540746773013717
```
```text
1.8540746773013717
1.5707963267948966
1.8540746773013717
```

When every real argument is `numpy.float32`, the same name selects the 32-bit
calculation. The package never imports numpy. Existing explicit `_f32` names
remain available and return Python floats, complex numbers or records.
For example, after `import numpy as np`, `em.ellipk(np.float32(0.5))` returns
`1.8540745973587036`. Values outside the finite f32 range raise an error.
A mixture of float32 and ordinary floats uses 64-bit arithmetic.

Complex-only functions have no ratio form: complex values are not scalar ratios.
For complex Jacobi functions, only the real parameter `m` selects a number form.
`l_series` retains its caller-provided list and its `(value, tail_bound)` result;
its ratio form applies only to `s`. It has no f32 form because the present C
binding exposes only the double-valued record. `sato_tate_angle` has only integer
inputs, so its name cannot select f32 by a real argument type. Use its ordinary
float result. `euler_factor` selects f32 from `s` and keeps its integer flags.

The present binding has no separate `theta1_tau`, `theta2_tau`, `theta3_tau` or
`theta4_tau` entry: `theta_tau` returns all four values as a record instead.
The Rust helpers `check_correlation`, `propagate_std_dev`, `near_limit`, `seam`,
`require_slope` and `round_once` have no public Python scalar entry. Correlation
matrices and propagation arrays stay in the existing measured-number binding;
these helpers do not introduce new number forms here.

## Uncertain numbers

See the [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/guide/numbers-with-an-uncertainty.md) for an example in each language.

A plain call does not change. A caller who has a measured number can pass an object that has the attributes `nominal` and `std_dev` (for example `pyrmathuncertain.Uncertain`) in any argument, mixed with plain numbers. The package does not import that library. The names, the order of the inputs and the value of the result are the same.

```text
import pyrmathellipticmodular as em

em.ellipk(0.5)                  # plain: 1.8540746773013717
em.ellipk(Uncertain(0.5, 0.01)) # uncertain: same value, with std_dev
```

- The value of an uncertain result has the same bits as the plain result. The std_dev has the unit of the input.
- The result is made with the operators of your objects, so a correlation with other numbers stays.
- If a nominal value is within 2 standard deviations of the end of its range, the call gives the full result and `NearLimitWarning` (a `UserWarning`) that names the input.
- `jacobi_sn_cn_dn` gives a `SnCnDnUncertain`. A field that is unavailable is `None`, and `unavailable` gives the reason. A function with one output raises `UnavailableError`.
- A std_dev that is negative, infinite or NaN raises `BadStdDevError`.
- Only the 64-bit functions with real inputs take uncertain numbers. The `_f32` functions, the complex functions and `reduce_tau` do not (see `docs/uncertainty-scope.md`).

## Accuracy
The [validation report](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/validation-report.json) lists each function that has reference rows, in 64-bit and in 32-bit. A test checks that each documented function is in the report or has a stated reason why it is not.
Each row compares a result with a high-precision reference value (mpmath at 60 digits), with `scipy.special` where it has the function, and with known identities.
The report gives a `worst` number for each function. It is the measured error divided by the machine epsilon times the size of the value. It is not a guarantee of relative error.
The largest `worst` number in 64-bit is 18140, for `jacobi_cn`. In 32-bit it is 44.1, for `jacobi_cn`.
The report covers the functions of the first releases of the core. It has no row for some newer functions, for example the Carlson integrals.

## Release notes
Newest first. Only changes that a Python user can see are here.

- **0.1.2 (2026-12-14):** New pages. Each function has a section in plain words with its inputs, its result, its errors and an example. No change to the functions or their results.
- **0.1.1 (2026-12-09 on PyPI):** The package is on PyPI. It works in 64-bit and in 32-bit (`_f32` forms). It has a checked example.

Read the [full change log](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/CHANGELOG.d/_frame.md).

## Help
Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-elliptic-modular/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
