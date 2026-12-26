# ricemath-elliptic-modular, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/perl.md) | [COBOL](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/cobol/README.md) | [Java](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#vb)

This library calculates a group of special math functions. They are called elliptic functions, theta functions and modular functions.
An engineer or a scientist uses them when a plain sine or cosine is not enough.
One example is a pendulum that swings far. Its time for one swing needs an elliptic integral.
Another example is the length of the curve of an ellipse.
You give the library a number. It gives back the value, or a clear error when the input is not valid.
It works with `f32` and `f64` numbers, and it needs no extra memory.

This page is for a person who types formulas in Excel cells. Every formula starts with `ELLIPTIC.`, for example `=ELLIPTIC.ELLIPK(0.5)`. Excel uses double precision (`f64`) only. The [XLL page](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/excel-xll.md) gives the install and technical text of the native add-in.

## Install

There are two add-ins. Both give the same formula names. Load only one of them in an Excel session.

- **Office add-in** (this page). It runs in Excel on the web, on Mac and on Windows, where Excel supports Office.js custom functions and SharedRuntime 1.1. It needs a small web server on your own computer.
- **XLL** (a native add-in file). It runs in 64-bit Excel for Windows desktop only. It needs no web server. Choose it on Windows when you want a plain file. Its install steps are in the [XLL page](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/excel-xll.md). It has a different function list, and a complex input is a range of two cells there.

Neither add-in is in a package registry or in AppSource. You build them from a checkout of the repository. Neither add-in is signed.

Steps for the Office add-in (Node 22 or later, Rust with the `wasm32-unknown-unknown` target, run from the repository root):

```sh
rustup target add wasm32-unknown-unknown
cargo build --offline --locked --release -p ricemath-elliptic-modular-wasm --target wasm32-unknown-unknown
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_elliptic_modular_wasm.wasm target/wasm/elliptic-modular.wasm
node excel/tools/addin.mjs build target/excel/dist
```

1. Serve the folder `target/excel/dist` over HTTPS at `https://localhost:3000`. Trust the local certificate. Keep the folder layout: the page URL is `https://localhost:3000/excel/src/functions.html`.
2. In Excel, choose **Insert > Add-ins > Upload My Add-in**. Choose `target/excel/dist/excel/manifest.xml`.
3. Type `=ELLIPTIC.ELLIPK(0.5)` in a cell. The first call can be slow while the add-in starts.

There is no import line. The formulas work in every cell after the add-in loads. Your Excel locale can need semicolons between arguments, as in `=ELLIPTIC.ELLIPK(0.5)`, `=ELLIPTIC.JACOBI_SN(0.3;0.5)`.

## Quick start

Type each formula in a cell. A formula that gives several numbers fills cells to the right. Leave those cells empty. The table shows five formulas with results and two formulas that give an error. The text in parentheses is the hover message of the error cell. Numbers have 12 significant digits here. The cell holds the full double.

<!-- expected output of excel/examples/example.ts -->
```text
Formula                                | Cells (left to right; error hover message)
=ELLIPTIC.ELLIPK(0.5)                  | 1.85407467730
=ELLIPTIC.NOME(0.5)                    | 0.0432139182638
=ELLIPTIC.JACOBI_SN_CN_DN(0.3,0.5)     | 0.293412733168  0.955985861828  0.978240504174
=ELLIPTIC.THETA3(0.3,-0.2,0.1,0)       | 1.17854643132  0.0465511946764
=ELLIPTIC.DEDEKIND_ETA(0,1)            | 0.768225422326  0.00000000000
=ELLIPTIC.ELLIPK(2)                    | #NUM! (input m: outside the domain of the function)
=ELLIPTIC.THETA3(0,0,0.7,0)            | #VALUE! (input q: modulus exceeds THETA_Q_MAX)
```

The test `excel/tests/docs.test.ts` runs the Node program in the Technical notes and compares its output with this table.

## Functions

The table is the index. Each name links to its section. Every number input must be finite. The parameter is `m = k^2`, not the modulus `k`. Angles `phi` and the theta argument `z` are in radians. Most other values have no unit. The Weierstrass `z` is in lattice units. Complex values use two arguments, real part then imaginary part. Never use an Excel complex string.

| Excel name | Arguments | What it gives |
| --- | --- | --- |
| [`ELLIPTIC.ELLIPK`](#ellipticellipk) | `m` | Complete elliptic integral of the first kind K(m). |
| [`ELLIPTIC.ELLIPE`](#ellipticellipe) | `m` | Complete elliptic integral of the second kind E(m). |
| [`ELLIPTIC.CARLSON_RF`](#ellipticcarlson_rf) | `x`, `y`, `z` | Carlson's symmetric first-kind integral RF(x, y, z). |
| [`ELLIPTIC.CARLSON_RD`](#ellipticcarlson_rd) | `x`, `y`, `z` | Carlson's symmetric second-kind integral RD(x, y, z). |
| [`ELLIPTIC.CARLSON_RC`](#ellipticcarlson_rc) | `x`, `y` | Carlson degenerate integral RC, including its real principal value. |
| [`ELLIPTIC.ELLIPF`](#ellipticellipf) | `phi`, `m` | Real incomplete first-kind integral F(phi|m). |
| [`ELLIPTIC.ELLIPE_INCOMPLETE`](#ellipticellipe_incomplete) | `phi`, `m` | Real incomplete second-kind integral E(phi|m). |
| [`ELLIPTIC.CARLSON_RJ`](#ellipticcarlson_rj) | `x`, `y`, `z`, `p` | Carlson symmetric third-kind integral RJ(x,y,z,p). |
| [`ELLIPTIC.CARLSON_RG`](#ellipticcarlson_rg) | `x`, `y`, `z` | Carlson symmetric second-kind integral RG(x,y,z). |
| [`ELLIPTIC.ELLIPPI`](#ellipticellippi) | `n`, `m` | Complete real third-kind integral Pi(n|m). |
| [`ELLIPTIC.ELLIPPI_INCOMPLETE`](#ellipticellippi_incomplete) | `n`, `phi`, `m` | Real incomplete third-kind integral Pi(n;phi|m). |
| [`ELLIPTIC.JACOBI_SN_CN_DN`](#ellipticjacobi_sn_cn_dn) | `u`, `m` | Jacobi sn, cn, dn of a real argument. |
| [`ELLIPTIC.JACOBI_SN`](#ellipticjacobi_sn) | `u`, `m` | Jacobi sn of a real argument. |
| [`ELLIPTIC.JACOBI_CN`](#ellipticjacobi_cn) | `u`, `m` | Jacobi cn of a real argument. |
| [`ELLIPTIC.JACOBI_DN`](#ellipticjacobi_dn) | `u`, `m` | Jacobi dn of a real argument. |
| [`ELLIPTIC.JACOBI_SN_CN_DN_ANY_M`](#ellipticjacobi_sn_cn_dn_any_m) | `u`, `m` | Jacobi sn, cn, dn of a real argument. |
| [`ELLIPTIC.JACOBI_SN_ANY_M`](#ellipticjacobi_sn_any_m) | `u`, `m` | Jacobi sn of a real argument. |
| [`ELLIPTIC.JACOBI_CN_ANY_M`](#ellipticjacobi_cn_any_m) | `u`, `m` | Jacobi cn of a real argument. |
| [`ELLIPTIC.JACOBI_DN_ANY_M`](#ellipticjacobi_dn_any_m) | `u`, `m` | Jacobi dn of a real argument. |
| [`ELLIPTIC.JACOBI_AM`](#ellipticjacobi_am) | `u`, `m` | Continuous Jacobi amplitude in radians. |
| [`ELLIPTIC.JACOBI_ARCSN`](#ellipticjacobi_arcsn) | `x`, `m` | Principal inverse Jacobi sine. |
| [`ELLIPTIC.JACOBI_ARCCN`](#ellipticjacobi_arccn) | `x`, `m` | Principal inverse Jacobi cosine. |
| [`ELLIPTIC.JACOBI_ARCDN`](#ellipticjacobi_arcdn) | `x`, `m` | Principal inverse Jacobi delta amplitude. |
| [`ELLIPTIC.JACOBI_EPSILON`](#ellipticjacobi_epsilon) | `u`, `m` | Jacobi epsilon E(am(u|m)|m). |
| [`ELLIPTIC.JACOBI_ZETA`](#ellipticjacobi_zeta) | `u`, `m` | Jacobi zeta epsilon(u) - u E(m) / K(m). |
| [`ELLIPTIC.JACOBI_SN_CN_DN_COMPLEX`](#ellipticjacobi_sn_cn_dn_complex) | `zRe`, `zIm`, `m` | Jacobi sn, cn, dn of a complex argument. |
| [`ELLIPTIC.JACOBI_SN_COMPLEX`](#ellipticjacobi_sn_complex) | `zRe`, `zIm`, `m` | Jacobi sn of a complex argument. |
| [`ELLIPTIC.JACOBI_CN_COMPLEX`](#ellipticjacobi_cn_complex) | `zRe`, `zIm`, `m` | Jacobi cn of a complex argument. |
| [`ELLIPTIC.JACOBI_DN_COMPLEX`](#ellipticjacobi_dn_complex) | `zRe`, `zIm`, `m` | Jacobi dn of a complex argument. |
| [`ELLIPTIC.REDUCE_TAU`](#ellipticreduce_tau) | `tauRe`, `tauIm` | Reduce a period ratio to the modular fundamental domain. |
| [`ELLIPTIC.DEDEKIND_ETA`](#ellipticdedekind_eta) | `tauRe`, `tauIm` | Dedekind eta of a period ratio. |
| [`ELLIPTIC.EISENSTEIN_E2`](#ellipticeisenstein_e2) | `tauRe`, `tauIm` | Normalized weight-2 Eisenstein series. |
| [`ELLIPTIC.NOME`](#ellipticnome) | `m` | Elliptic nome q(m), with m = k^2. |
| [`ELLIPTIC.PARAMETER_FROM_NOME`](#ellipticparameter_from_nome) | `q` | Elliptic parameter m(q) from the real nome. |
| [`ELLIPTIC.THETA1`](#elliptictheta1) | `zRe`, `zIm`, `qRe`, `qIm` | Jacobi theta1 with the principal nome branch. |
| [`ELLIPTIC.THETA2`](#elliptictheta2) | `zRe`, `zIm`, `qRe`, `qIm` | Jacobi theta2 with the principal nome branch. |
| [`ELLIPTIC.THETA3`](#elliptictheta3) | `zRe`, `zIm`, `qRe`, `qIm` | Jacobi theta3 with the principal nome branch. |
| [`ELLIPTIC.THETA4`](#elliptictheta4) | `zRe`, `zIm`, `qRe`, `qIm` | Jacobi theta4 with the principal nome branch. |
| [`ELLIPTIC.THETA1_PRIME`](#elliptictheta1_prime) | `zRe`, `zIm`, `qRe`, `qIm` | Derivative of Jacobi theta1 with respect to z. |
| [`ELLIPTIC.THETA2_PRIME`](#elliptictheta2_prime) | `zRe`, `zIm`, `qRe`, `qIm` | Derivative of Jacobi theta2 with respect to z. |
| [`ELLIPTIC.THETA3_PRIME`](#elliptictheta3_prime) | `zRe`, `zIm`, `qRe`, `qIm` | Derivative of Jacobi theta3 with respect to z. |
| [`ELLIPTIC.THETA4_PRIME`](#elliptictheta4_prime) | `zRe`, `zIm`, `qRe`, `qIm` | Derivative of Jacobi theta4 with respect to z. |
| [`ELLIPTIC.THETA_TAU`](#elliptictheta_tau) | `zRe`, `zIm`, `tauRe`, `tauIm` | Four Jacobi theta values with continuous tau phase. |
| [`ELLIPTIC.EISENSTEIN_E4`](#ellipticeisenstein_e4) | `tauRe`, `tauIm` | Normalized weight-4 Eisenstein series. |
| [`ELLIPTIC.EISENSTEIN_E6`](#ellipticeisenstein_e6) | `tauRe`, `tauIm` | Normalized weight-6 Eisenstein series. |
| [`ELLIPTIC.MODULAR_DISCRIMINANT`](#ellipticmodular_discriminant) | `tauRe`, `tauIm` | Modular discriminant Delta = eta^24. |
| [`ELLIPTIC.KLEIN_J`](#ellipticklein_j) | `tauRe`, `tauIm` | Klein invariant normalized by j(i) = 1728. |
| [`ELLIPTIC.WEIERSTRASS_G2`](#ellipticweierstrass_g2) | `tauRe`, `tauIm` | Weierstrass invariant g2 of the lattice Z + Z tau. |
| [`ELLIPTIC.WEIERSTRASS_G3`](#ellipticweierstrass_g3) | `tauRe`, `tauIm` | Weierstrass invariant g3 of the lattice Z + Z tau. |
| [`ELLIPTIC.WEIERSTRASS_P`](#ellipticweierstrass_p) | `zRe`, `zIm`, `tauRe`, `tauIm` | Weierstrass p of the lattice Z + Z tau. |
| [`ELLIPTIC.WEIERSTRASS_P_PRIME`](#ellipticweierstrass_p_prime) | `zRe`, `zIm`, `tauRe`, `tauIm` | Derivative of Weierstrass p with respect to z. |
| [`ELLIPTIC.WEIERSTRASS_ZETA`](#ellipticweierstrass_zeta) | `zRe`, `zIm`, `tauRe`, `tauIm` | Weierstrass zeta of the lattice Z + Z tau. |
| [`ELLIPTIC.WEIERSTRASS_SIGMA`](#ellipticweierstrass_sigma) | `zRe`, `zIm`, `tauRe`, `tauIm` | Weierstrass sigma normalized by sigma(z) ~ z. |
| [`ELLIPTIC.CURVE_DISCRIMINANT`](#ellipticcurve_discriminant) | `a`, `b` | Exact discriminant -16 (4 A^3 + 27 B^2) of the curve y^2 = x^3 + A x + B. |
| [`ELLIPTIC.CURVE_J_INVARIANT`](#ellipticcurve_j_invariant) | `a`, `b` | The j-invariant of the curve y^2 = x^3 + A x + B as a floating-point number. |
| [`ELLIPTIC.CURVE_J_INVARIANT_FRACTION`](#ellipticcurve_j_invariant_fraction) | `a`, `b` | The j-invariant of the curve y^2 = x^3 + A x + B as a reduced fraction. |
| [`ELLIPTIC.CURVE_IS_ON_CURVE`](#ellipticcurve_is_on_curve) | `a`, `b`, `p`, `pt` | Tests if a point is on the curve y^2 = x^3 + A x + B over the prime field F_p. |
| [`ELLIPTIC.CURVE_NEG`](#ellipticcurve_neg) | `a`, `b`, `p`, `pt` | The negative of a point of the curve over F_p. |
| [`ELLIPTIC.CURVE_ADD`](#ellipticcurve_add) | `a`, `b`, `p`, `p1`, `p2` | The sum of two points of the curve over F_p. |
| [`ELLIPTIC.CURVE_DOUBLE`](#ellipticcurve_double) | `a`, `b`, `p`, `pt` | Twice a point of the curve over F_p. |
| [`ELLIPTIC.CURVE_SCALAR_MUL`](#ellipticcurve_scalar_mul) | `a`, `b`, `p`, `pt`, `k` | The point k P of the curve over F_p, for a point P and a whole number k. |
| [`ELLIPTIC.CURVE_POINT_COUNT`](#ellipticcurve_point_count) | `a`, `b`, `p` | The number of points of the curve over F_p; the method follows the size of p. |
| [`ELLIPTIC.CURVE_POINT_COUNT_LEGENDRE`](#ellipticcurve_point_count_legendre) | `a`, `b`, `p` | The number of points of the curve over F_p by the Legendre sum (use it for small p). |
| [`ELLIPTIC.CURVE_POINT_COUNT_BSGS`](#ellipticcurve_point_count_bsgs) | `a`, `b`, `p` | The number of points of the curve over F_p by baby steps and giant steps. |
| [`ELLIPTIC.CURVE_POINT_COUNT_WORK_LEN`](#ellipticcurve_point_count_work_len) | `p` | The number of 64-bit work values that the point count of the prime p uses; the add-in makes this memory. |
| [`ELLIPTIC.CURVE_IS_PRIME`](#ellipticcurve_is_prime) | `n` | Tests if a whole number below 2^64 is prime. |
| [`ELLIPTIC.FROBENIUS_TRACE`](#ellipticfrobenius_trace) | `p`, `count` | The Frobenius trace a_p = p + 1 - count; the Hasse bound is checked. |
| [`ELLIPTIC.SATO_TATE_ANGLE`](#ellipticsato_tate_angle) | `aP`, `p` | The Sato-Tate angle acos(a_p / (2 sqrt p)). |
| [`ELLIPTIC.EULER_FACTOR`](#ellipticeuler_factor) | `aP`, `p`, `good`, `s` | The Euler factor of the L-series at the prime p and the real number s. |
| [`ELLIPTIC.L_COEFFICIENTS`](#ellipticl_coefficients) | `ap`, `bad` | The coefficients a(1) to a(n) of the L-series from the traces. Index i of each list is the number n = i + 1. |
| [`ELLIPTIC.L_SERIES`](#ellipticl_series) | `coeffs`, `s` | The partial sum of a(n) n^(-s) of the L-series. |
| [`ELLIPTIC.L_SERIES_TAIL_BOUND`](#ellipticl_series_tail_bound) | `coeffs`, `s` | A bound of the rest of the L-series sum for the same inputs. |
| [`ELLIPTIC.L_VALUE_AT_1`](#ellipticl_value_at_1) | `coeffs`, `conductor`, `rootNumber` | The value L(E, 1) of the L-series at 1 from the coefficients, the conductor and the root number. |
| [`ELLIPTIC.L_VALUE_AT_1_TAIL_BOUND`](#ellipticl_value_at_1_tail_bound) | `coeffs`, `conductor`, `rootNumber` | A bound of the rest of the sum for L(E, 1) with the same inputs. |

### `ELLIPTIC.ELLIPK`

**In plain words:** Gives the quarter length of the swing path for a pendulum, in a scaled form. You need it when a problem has an ellipse shape or a large swing. The answer is the complete elliptic integral of the first kind, K.

**Call:** `=ELLIPTIC.ELLIPK(m)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | number | dimensionless | Parameter m = k^2 (not the modulus k) | Dimensionless parameter m = k^2, finite and at most 1 (negative is valid). |

**Result:** a number, no unit unless the table above names one. One number in one cell. A real number greater than 0. It is pi/2 when `m` is 0.

**Errors:** The function fails when: `m` is not finite or is more than 1. It also fails at `m` = 1, where the value is infinite. It can fail when the iteration does not settle. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above.

**Example:**

```text
=ELLIPTIC.ELLIPK(0.5)
1.85407467730
```

**Method:** It uses the arithmetic-geometric mean (AGM): two numbers are averaged again and again until they are equal.

### `ELLIPTIC.ELLIPE`

**In plain words:** Gives the arc length of an ellipse, in a scaled form. You need it when you must find how long the curve of an ellipse is. The answer is the complete elliptic integral of the second kind, E.

**Call:** `=ELLIPTIC.ELLIPE(m)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | number | dimensionless | Parameter m = k^2 (not the modulus k) | Dimensionless parameter m = k^2, finite and at most 1 (negative is valid). |

**Result:** a number, no unit unless the table above names one. One number in one cell. A real number. It is pi/2 when `m` is 0 and 1 when `m` is 1.

**Errors:** The function fails when: `m` is not finite or is more than 1. It can fail when the iteration does not settle. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above.

**Example:**

```text
=ELLIPTIC.ELLIPE(0.5)
1.35064388105
```

**Method:** It uses the arithmetic-geometric mean (AGM) with a running sum.

### `ELLIPTIC.CARLSON_RF`

**In plain words:** Gives the value of one special function. Carlson's symmetric first-kind integral RF(x, y, z). Use it when your problem needs this quantity.

**Call:** `=ELLIPTIC.CARLSON_RF(x, y, z)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number | dimensionless | Argument x | Finite and nonnegative, dimensionless; at most one of x, y, z is zero. |
| `y` | number | dimensionless | Argument y | Finite and nonnegative, dimensionless. |
| `z` | number | dimensionless | Argument z | Finite and nonnegative, dimensionless. |

**Result:** a number, no unit unless the table above names one. One number in one cell.

**Errors:** The function fails when: an input is outside its limits, or the result is a pole or has no finite value. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above.

**Example:**

```text
=ELLIPTIC.CARLSON_RF(1,2,3)
0.726945935469
```

**Method:** It evaluates this function of the library: carlson's symmetric first-kind integral RF(x, y, z).

### `ELLIPTIC.CARLSON_RD`

**In plain words:** Gives the value of one special function. Carlson's symmetric second-kind integral RD(x, y, z). Use it when your problem needs this quantity.

**Call:** `=ELLIPTIC.CARLSON_RD(x, y, z)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number | dimensionless | Argument x | Finite and nonnegative, dimensionless; at most one of x, y is zero. |
| `y` | number | dimensionless | Argument y | Finite and nonnegative, dimensionless. |
| `z` | number | dimensionless | Argument z | Finite and greater than zero, dimensionless. |

**Result:** a number, no unit unless the table above names one. One number in one cell.

**Errors:** The function fails when: an input is outside its limits, or the result is a pole or has no finite value. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above.

**Example:**

```text
=ELLIPTIC.CARLSON_RD(1,2,3)
0.290460281029
```

**Method:** It evaluates this function of the library: carlson's symmetric second-kind integral RD(x, y, z).

### `ELLIPTIC.CARLSON_RC`

**In plain words:** Gives the value of one special function. Carlson degenerate integral RC, including its real principal value. Use it when your problem needs this quantity.

**Call:** `=ELLIPTIC.CARLSON_RC(x, y)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number | dimensionless | Argument x | Finite dimensionless argument, nonnegative. |
| `y` | number | dimensionless | Argument y | Finite dimensionless argument, nonzero; negative selects principal value. |

**Result:** a number, no unit unless the table above names one. One number in one cell.

**Errors:** The function fails when: an input is outside its limits, or the result is a pole or has no finite value. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above.

**Example:**

```text
=ELLIPTIC.CARLSON_RC(1,2)
0.785398163397
```

**Method:** It evaluates this function of the library: carlson degenerate integral RC, including its real principal value.

### `ELLIPTIC.ELLIPF`

**In plain words:** Gives the value of one special function. Real incomplete first-kind integral F(phi|m). Use it when your problem needs this quantity.

**Call:** `=ELLIPTIC.ELLIPF(phi, m)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `phi` | number | radians | Amplitude angle | Finite amplitude in radians. |
| `m` | number | dimensionless | Parameter m = k^2 (not the modulus k) | Dimensionless parameter m = k^2, finite; at most 1. |

**Result:** a number, no unit unless the table above names one. One number in one cell.

**Errors:** The function fails when: an input is outside its limits, or the result is a pole or has no finite value. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above.

**Example:**

```text
=ELLIPTIC.ELLIPF(0.5,0.5)
0.510467135628
```

**Method:** It evaluates this function of the library: real incomplete first-kind integral F(phi|m).

### `ELLIPTIC.ELLIPE_INCOMPLETE`

**In plain words:** Gives the value of one special function. Real incomplete second-kind integral E(phi|m). Use it when your problem needs this quantity.

**Call:** `=ELLIPTIC.ELLIPE_INCOMPLETE(phi, m)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `phi` | number | radians | Amplitude angle | Finite amplitude in radians. |
| `m` | number | dimensionless | Parameter m = k^2 (not the modulus k) | Dimensionless parameter m = k^2, finite; at most 1. |

**Result:** a number, no unit unless the table above names one. One number in one cell.

**Errors:** The function fails when: an input is outside its limits, or the result is a pole or has no finite value. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above.

**Example:**

```text
=ELLIPTIC.ELLIPE_INCOMPLETE(0.5,0.5)
0.489910959793
```

**Method:** It evaluates this function of the library: real incomplete second-kind integral E(phi|m).

### `ELLIPTIC.CARLSON_RJ`

**In plain words:** Gives the value of one special function. Carlson symmetric third-kind integral RJ(x,y,z,p). Use it when your problem needs this quantity.

**Call:** `=ELLIPTIC.CARLSON_RJ(x, y, z, p)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number | dimensionless | Argument x | Finite nonnegative dimensionless argument; at most one of x, y, z is zero. |
| `y` | number | dimensionless | Argument y | Finite nonnegative dimensionless argument. |
| `z` | number | dimensionless | Argument z | Finite nonnegative dimensionless argument. |
| `p` | number | dimensionless | Argument p | Finite dimensionless argument, greater than zero. |

**Result:** a number, no unit unless the table above names one. One number in one cell.

**Errors:** The function fails when: an input is outside its limits, or the result is a pole or has no finite value. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above.

**Example:**

```text
=ELLIPTIC.CARLSON_RJ(1,2,3,4)
0.239848099750
```

**Method:** It evaluates this function of the library: carlson symmetric third-kind integral RJ(x,y,z,p).

### `ELLIPTIC.CARLSON_RG`

**In plain words:** Gives the value of one special function. Carlson symmetric second-kind integral RG(x,y,z). Use it when your problem needs this quantity.

**Call:** `=ELLIPTIC.CARLSON_RG(x, y, z)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number | dimensionless | Argument x | Finite nonnegative dimensionless argument. |
| `y` | number | dimensionless | Argument y | Finite nonnegative dimensionless argument. |
| `z` | number | dimensionless | Argument z | Finite nonnegative dimensionless argument. |

**Result:** a number, no unit unless the table above names one. One number in one cell.

**Errors:** The function fails when: an input is outside its limits, or the result is a pole or has no finite value. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above.

**Example:**

```text
=ELLIPTIC.CARLSON_RG(1,2,3)
1.40184709999
```

**Method:** It evaluates this function of the library: carlson symmetric second-kind integral RG(x,y,z).

### `ELLIPTIC.ELLIPPI`

**In plain words:** Gives the value of one special function. Complete real third-kind integral Pi(n|m). Use it when your problem needs this quantity.

**Call:** `=ELLIPTIC.ELLIPPI(n, m)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | number | dimensionless | Characteristic n | Finite dimensionless characteristic, less than 1. |
| `m` | number | dimensionless | Parameter m = k^2 (not the modulus k) | Dimensionless parameter m = k^2, finite; less than 1. |

**Result:** a number, no unit unless the table above names one. One number in one cell.

**Errors:** The function fails when: an input is outside its limits, or the result is a pole or has no finite value. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above.

**Example:**

```text
=ELLIPTIC.ELLIPPI(0.3,0.5)
2.25037682194
```

**Method:** It evaluates this function of the library: complete real third-kind integral Pi(n|m).

### `ELLIPTIC.ELLIPPI_INCOMPLETE`

**In plain words:** Gives the value of one special function. Real incomplete third-kind integral Pi(n;phi|m). Use it when your problem needs this quantity.

**Call:** `=ELLIPTIC.ELLIPPI_INCOMPLETE(n, phi, m)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | number | dimensionless | Characteristic n | Finite dimensionless characteristic, less than 1. |
| `phi` | number | radians | Amplitude angle | Finite amplitude in radians. |
| `m` | number | dimensionless | Parameter m = k^2 (not the modulus k) | Dimensionless parameter m = k^2, finite; at most 1. |

**Result:** a number, no unit unless the table above names one. One number in one cell.

**Errors:** The function fails when: an input is outside its limits, or the result is a pole or has no finite value. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above.

**Example:**

```text
=ELLIPTIC.ELLIPPI_INCOMPLETE(0.3,0.5,0.5)
0.523349815090
```

**Method:** It evaluates this function of the library: real incomplete third-kind integral Pi(n;phi|m).

### `ELLIPTIC.JACOBI_SN_CN_DN`

**In plain words:** Gives the three Jacobi values for one input, in one call. You need it when you want more than one of sn, cn and dn, because it costs less than three calls.

**Call:** `=ELLIPTIC.JACOBI_SN_CN_DN(u, m)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `u` | number | dimensionless | Real argument u | Finite dimensionless real argument. |
| `m` | number | dimensionless | Parameter m = k^2 (not the modulus k) | Dimensionless parameter m = k^2, finite; [0, 1]. |

**Result:** a number, no unit unless the table above names one. 3 cells in one row: sn, cn, dn. Three real numbers: sn, cn and dn.

**Errors:** The function fails when: `u` is not finite. `m` is not a number from 0 to 1. It can fail when the iteration does not settle. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above.

**Example:**

```text
=ELLIPTIC.JACOBI_SN_CN_DN(0.3,0.5)
0.293412733168  0.955985861828  0.978240504174
```

**Method:** It uses the descending Landen transformation: a chain of steps that makes the problem smaller each time.

### `ELLIPTIC.JACOBI_SN`

**In plain words:** Tells you the sine-like Jacobi value. You need it when you track the position of a swinging pendulum.

**Call:** `=ELLIPTIC.JACOBI_SN(u, m)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `u` | number | dimensionless | Real argument u | Finite dimensionless real argument. |
| `m` | number | dimensionless | Parameter m = k^2 (not the modulus k) | Dimensionless parameter m = k^2, finite; [0, 1]. |

**Result:** a number, no unit unless the table above names one. One number in one cell. A real number from -1 to 1.

**Errors:** The function fails when: `u` is not finite. `m` is not a number from 0 to 1. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above.

**Example:**

```text
=ELLIPTIC.JACOBI_SN(0.3,0.5)
0.293412733168
```

**Method:** It uses the descending Landen transformation.

### `ELLIPTIC.JACOBI_CN`

**In plain words:** Tells you the cosine-like Jacobi value. You need it when you want the other part of the swing, next to sn.

**Call:** `=ELLIPTIC.JACOBI_CN(u, m)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `u` | number | dimensionless | Real argument u | Finite dimensionless real argument. |
| `m` | number | dimensionless | Parameter m = k^2 (not the modulus k) | Dimensionless parameter m = k^2, finite; [0, 1]. |

**Result:** a number, no unit unless the table above names one. One number in one cell. A real number from -1 to 1.

**Errors:** The function fails when: `u` is not finite. `m` is not a number from 0 to 1. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above.

**Example:**

```text
=ELLIPTIC.JACOBI_CN(0.3,0.5)
0.955985861828
```

**Method:** It uses the descending Landen transformation.

### `ELLIPTIC.JACOBI_DN`

**In plain words:** Tells you the third Jacobi value, dn. You need it when a formula asks for the rate of change of the angle.

**Call:** `=ELLIPTIC.JACOBI_DN(u, m)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `u` | number | dimensionless | Real argument u | Finite dimensionless real argument. |
| `m` | number | dimensionless | Parameter m = k^2 (not the modulus k) | Dimensionless parameter m = k^2, finite; [0, 1]. |

**Result:** a number, no unit unless the table above names one. One number in one cell. A real number. It is never less than the square root of 1 - `m`.

**Errors:** The function fails when: `u` is not finite. `m` is not a number from 0 to 1. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above.

**Example:**

```text
=ELLIPTIC.JACOBI_DN(0.3,0.5)
0.978240504174
```

**Method:** It uses the descending Landen transformation.

### `ELLIPTIC.JACOBI_SN_CN_DN_ANY_M`

**In plain words:** Gives the value of one special function. Jacobi sn, cn, dn of a real argument. Use it when your problem needs this quantity.

**Call:** `=ELLIPTIC.JACOBI_SN_CN_DN_ANY_M(u, m)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `u` | number | dimensionless | Real argument u | Finite dimensionless real argument. |
| `m` | number | dimensionless | Parameter m = k^2 (not the modulus k) | Dimensionless parameter m = k^2, finite; any finite value. |

**Result:** a number, no unit unless the table above names one. 3 cells in one row: sn, cn, dn.

**Errors:** The function fails when: an input is outside its limits, or the result is a pole or has no finite value. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above.

**Example:**

```text
=ELLIPTIC.JACOBI_SN_CN_DN_ANY_M(0.3,-1)
0.299757163913  0.954015535871  1.04396089837
```

**Method:** It evaluates this function of the library: jacobi sn, cn, dn of a real argument.

### `ELLIPTIC.JACOBI_SN_ANY_M`

**In plain words:** Gives the value of one special function. Jacobi sn of a real argument. Use it when your problem needs this quantity.

**Call:** `=ELLIPTIC.JACOBI_SN_ANY_M(u, m)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `u` | number | dimensionless | Real argument u | Finite dimensionless real argument. |
| `m` | number | dimensionless | Parameter m = k^2 (not the modulus k) | Dimensionless parameter m = k^2, finite; any finite value. |

**Result:** a number, no unit unless the table above names one. One number in one cell.

**Errors:** The function fails when: an input is outside its limits, or the result is a pole or has no finite value. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above.

**Example:**

```text
=ELLIPTIC.JACOBI_SN_ANY_M(0.3,-1)
0.299757163913
```

**Method:** It evaluates this function of the library: jacobi sn of a real argument.

### `ELLIPTIC.JACOBI_CN_ANY_M`

**In plain words:** Gives the value of one special function. Jacobi cn of a real argument. Use it when your problem needs this quantity.

**Call:** `=ELLIPTIC.JACOBI_CN_ANY_M(u, m)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `u` | number | dimensionless | Real argument u | Finite dimensionless real argument. |
| `m` | number | dimensionless | Parameter m = k^2 (not the modulus k) | Dimensionless parameter m = k^2, finite; any finite value. |

**Result:** a number, no unit unless the table above names one. One number in one cell.

**Errors:** The function fails when: an input is outside its limits, or the result is a pole or has no finite value. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above.

**Example:**

```text
=ELLIPTIC.JACOBI_CN_ANY_M(0.3,-1)
0.954015535871
```

**Method:** It evaluates this function of the library: jacobi cn of a real argument.

### `ELLIPTIC.JACOBI_DN_ANY_M`

**In plain words:** Gives the value of one special function. Jacobi dn of a real argument. Use it when your problem needs this quantity.

**Call:** `=ELLIPTIC.JACOBI_DN_ANY_M(u, m)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `u` | number | dimensionless | Real argument u | Finite dimensionless real argument. |
| `m` | number | dimensionless | Parameter m = k^2 (not the modulus k) | Dimensionless parameter m = k^2, finite; any finite value. |

**Result:** a number, no unit unless the table above names one. One number in one cell.

**Errors:** The function fails when: an input is outside its limits, or the result is a pole or has no finite value. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above.

**Example:**

```text
=ELLIPTIC.JACOBI_DN_ANY_M(0.3,-1)
1.04396089837
```

**Method:** It evaluates this function of the library: jacobi dn of a real argument.

### `ELLIPTIC.JACOBI_AM`

**In plain words:** Tells you the angle of the swing, in radians, that matches the input `u`. You need it when you want an angle and not a position.

**Call:** `=ELLIPTIC.JACOBI_AM(u, m)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `u` | number | dimensionless | Real argument u | Finite dimensionless real argument. |
| `m` | number | dimensionless | Parameter m = k^2 (not the modulus k) | Dimensionless parameter m = k^2, finite; [0, 1]. |

**Result:** a number, no unit unless the table above names one. One number in one cell. A real number, in radians.

**Errors:** The function fails when: `u` is not finite. `m` is not a number from 0 to 1. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above.

**Example:**

```text
=ELLIPTIC.JACOBI_AM(0.3,0.5)
0.297794749130
```

**Method:** It uses the descending Landen transformation and builds the angle from its steps.

### `ELLIPTIC.JACOBI_ARCSN`

**In plain words:** Gives the value of one special function. Principal inverse Jacobi sine. Use it when your problem needs this quantity.

**Call:** `=ELLIPTIC.JACOBI_ARCSN(x, m)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number | dimensionless | Argument x | Finite dimensionless value in [-1, 1]. |
| `m` | number | dimensionless | Parameter m = k^2 (not the modulus k) | Dimensionless parameter m = k^2, finite; [0, 1]. |

**Result:** a number, no unit unless the table above names one. One number in one cell.

**Errors:** The function fails when: an input is outside its limits, or the result is a pole or has no finite value. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above.

**Example:**

```text
=ELLIPTIC.JACOBI_ARCSN(0.5,0.5)
0.535622732805
```

**Method:** It evaluates this function of the library: principal inverse Jacobi sine.

### `ELLIPTIC.JACOBI_ARCCN`

**In plain words:** Gives the value of one special function. Principal inverse Jacobi cosine. Use it when your problem needs this quantity.

**Call:** `=ELLIPTIC.JACOBI_ARCCN(x, m)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number | dimensionless | Argument x | Finite dimensionless value in [-1, 1]. |
| `m` | number | dimensionless | Parameter m = k^2 (not the modulus k) | Dimensionless parameter m = k^2, finite; [0, 1]. |

**Result:** a number, no unit unless the table above names one. One number in one cell.

**Errors:** The function fails when: an input is outside its limits, or the result is a pole or has no finite value. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above.

**Example:**

```text
=ELLIPTIC.JACOBI_ARCCN(0.5,0.5)
1.14242905805
```

**Method:** It evaluates this function of the library: principal inverse Jacobi cosine.

### `ELLIPTIC.JACOBI_ARCDN`

**In plain words:** Gives the value of one special function. Principal inverse Jacobi delta amplitude. Use it when your problem needs this quantity.

**Call:** `=ELLIPTIC.JACOBI_ARCDN(x, m)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number | dimensionless | Argument x | Finite dimensionless value in [sqrt(1 - m), 1]. |
| `m` | number | dimensionless | Parameter m = k^2 (not the modulus k) | Dimensionless parameter m = k^2, finite; (0, 1]. |

**Result:** a number, no unit unless the table above names one. One number in one cell.

**Errors:** The function fails when: an input is outside its limits, or the result is a pole or has no finite value. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above.

**Example:**

```text
=ELLIPTIC.JACOBI_ARCDN(0.9,0.5)
0.688792792396
```

**Method:** It evaluates this function of the library: principal inverse Jacobi delta amplitude.

### `ELLIPTIC.JACOBI_EPSILON`

**In plain words:** Gives the value of one special function. Jacobi epsilon E(am(u|m)|m). Use it when your problem needs this quantity.

**Call:** `=ELLIPTIC.JACOBI_EPSILON(u, m)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `u` | number | dimensionless | Real argument u | Finite dimensionless real argument. |
| `m` | number | dimensionless | Parameter m = k^2 (not the modulus k) | Dimensionless parameter m = k^2, finite; [0, 1]. |

**Result:** a number, no unit unless the table above names one. One number in one cell.

**Errors:** The function fails when: an input is outside its limits, or the result is a pole or has no finite value. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above.

**Example:**

```text
=ELLIPTIC.JACOBI_EPSILON(0.3,0.5)
0.295618455634
```

**Method:** It evaluates this function of the library: jacobi epsilon E(am(u|m)|m).

### `ELLIPTIC.JACOBI_ZETA`

**In plain words:** Gives the value of one special function. Jacobi zeta epsilon(u) - u E(m) / K(m). Use it when your problem needs this quantity.

**Call:** `=ELLIPTIC.JACOBI_ZETA(u, m)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `u` | number | dimensionless | Real argument u | Finite dimensionless real argument. |
| `m` | number | dimensionless | Parameter m = k^2 (not the modulus k) | Dimensionless parameter m = k^2, finite; [0, 1]. |

**Result:** a number, no unit unless the table above names one. One number in one cell.

**Errors:** The function fails when: an input is outside its limits, or the result is a pole or has no finite value. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above.

**Example:**

```text
=ELLIPTIC.JACOBI_ZETA(0.3,0.5)
0.0770764684777
```

**Method:** It evaluates this function of the library: jacobi zeta epsilon(u) - u E(m) / K(m).

### `ELLIPTIC.JACOBI_SN_CN_DN_COMPLEX`

**In plain words:** Gives the three Jacobi values for a complex input, in one call. You need it when your input has two parts, for example in a wave problem.

**Call:** `=ELLIPTIC.JACOBI_SN_CN_DN_COMPLEX(zRe, zIm, m)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | number | dimensionless | Real part of z | Finite dimensionless real part of z. |
| `zIm` | number | dimensionless | Imaginary part of z | Finite dimensionless imaginary part of z. |
| `m` | number | dimensionless | Parameter m = k^2 (not the modulus k) | Dimensionless parameter m = k^2, finite; [0, 1]. |

**Result:** a number, no unit unless the table above names one. 6 cells in one row: sn.re, sn.im, cn.re, cn.im, dn.re, dn.im. Three complex numbers: sn, cn and dn.

**Errors:** The function fails when: a part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole (a point where the value is infinite). It also fails when the result is not a finite number of the type. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above.

**Example:**

```text
=ELLIPTIC.JACOBI_SN_CN_DN_COMPLEX(0.3,0.2,0.5)
0.301848909507  0.188596676788  0.973588681105  -0.0584720245111  0.986438336782  -0.0288551747750
```

**Method:** It splits the input in two parts and joins the real Jacobi values with an addition formula.

### `ELLIPTIC.JACOBI_SN_COMPLEX`

**In plain words:** Tells you the sine-like Jacobi value for a complex input. You need it when the input is a complex number and you want only sn.

**Call:** `=ELLIPTIC.JACOBI_SN_COMPLEX(zRe, zIm, m)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | number | dimensionless | Real part of z | Finite dimensionless real part of z. |
| `zIm` | number | dimensionless | Imaginary part of z | Finite dimensionless imaginary part of z. |
| `m` | number | dimensionless | Parameter m = k^2 (not the modulus k) | Dimensionless parameter m = k^2, finite; [0, 1]. |

**Result:** a number, no unit unless the table above names one. 2 cells in one row: real part, imaginary part. A complex number.

**Errors:** The function fails when: a part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole. It also fails when the result is not a finite number of the type. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above.

**Example:**

```text
=ELLIPTIC.JACOBI_SN_COMPLEX(0.3,0.2,0.5)
0.301848909507  0.188596676788
```

**Method:** It takes sn from the joined complex values.

### `ELLIPTIC.JACOBI_CN_COMPLEX`

**In plain words:** Tells you the cosine-like Jacobi value for a complex input. You need it when the input is a complex number and you want only cn.

**Call:** `=ELLIPTIC.JACOBI_CN_COMPLEX(zRe, zIm, m)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | number | dimensionless | Real part of z | Finite dimensionless real part of z. |
| `zIm` | number | dimensionless | Imaginary part of z | Finite dimensionless imaginary part of z. |
| `m` | number | dimensionless | Parameter m = k^2 (not the modulus k) | Dimensionless parameter m = k^2, finite; [0, 1]. |

**Result:** a number, no unit unless the table above names one. 2 cells in one row: real part, imaginary part. A complex number.

**Errors:** The function fails when: a part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole. It also fails when the result is not a finite number of the type. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above.

**Example:**

```text
=ELLIPTIC.JACOBI_CN_COMPLEX(0.3,0.2,0.5)
0.973588681105  -0.0584720245111
```

**Method:** It takes cn from the joined complex values.

### `ELLIPTIC.JACOBI_DN_COMPLEX`

**In plain words:** Tells you the third Jacobi value for a complex input. You need it when the input is a complex number and you want only dn.

**Call:** `=ELLIPTIC.JACOBI_DN_COMPLEX(zRe, zIm, m)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | number | dimensionless | Real part of z | Finite dimensionless real part of z. |
| `zIm` | number | dimensionless | Imaginary part of z | Finite dimensionless imaginary part of z. |
| `m` | number | dimensionless | Parameter m = k^2 (not the modulus k) | Dimensionless parameter m = k^2, finite; [0, 1]. |

**Result:** a number, no unit unless the table above names one. 2 cells in one row: real part, imaginary part. A complex number.

**Errors:** The function fails when: a part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole. It also fails when the result is not a finite number of the type. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above.

**Example:**

```text
=ELLIPTIC.JACOBI_DN_COMPLEX(0.3,0.2,0.5)
0.986438336782  -0.0288551747750
```

**Method:** It takes dn from the joined complex values.

### `ELLIPTIC.REDUCE_TAU`

**In plain words:** Moves `tau` to the point of the same family that is easiest to use. You need it when you want the small, standard point for `tau` and the matrix that gets there.

**Call:** `=ELLIPTIC.REDUCE_TAU(tauRe, tauIm)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tauRe` | number | dimensionless | Real part of tau, the period ratio | Finite real part of the dimensionless period ratio. |
| `tauIm` | number | dimensionless | Imaginary part of tau, the period ratio | Finite imaginary part of the dimensionless period ratio, greater than zero. |

**Result:** a number, no unit unless the table above names one. 7 cells in one row: tau.re, tau.im, a, b, c, d, eta_root (an integer from 0 to 23). A `Reduced` value. It holds the new `tau`, the whole numbers `a`, `b`, `c` and `d` of the matrix, and `eta_root`, a whole number from 0 to 23.

**Errors:** The function fails when: `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type,. It also fails when the result is not a finite number of the type. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above.

**Example:**

```text
=ELLIPTIC.REDUCE_TAU(0.1,1.2)
0.100000000000  1.20000000000  1.00000000000  0.00000000000  0.00000000000  1.00000000000  0.00000000000
```

**Method:** It shifts and inverts `tau` step by step until it lies in the fundamental domain.

### `ELLIPTIC.DEDEKIND_ETA`

**In plain words:** Tells you the Dedekind eta value at `tau`. You need it when a number problem or a string model asks for eta.

**Call:** `=ELLIPTIC.DEDEKIND_ETA(tauRe, tauIm)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tauRe` | number | dimensionless | Real part of tau, the period ratio | Finite real part of the dimensionless period ratio. |
| `tauIm` | number | dimensionless | Imaginary part of tau, the period ratio | Finite imaginary part of the dimensionless period ratio, greater than zero. |

**Result:** a number, no unit unless the table above names one. 2 cells in one row: real part, imaginary part. A complex number.

**Errors:** The function fails when: `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above.

**Example:**

```text
=ELLIPTIC.DEDEKIND_ETA(0.1,1.2)
0.729844359380  0.0188831925200
```

**Method:** It moves `tau` to the fundamental domain, sums a product, and puts back the root of unity.

### `ELLIPTIC.EISENSTEIN_E2`

**In plain words:** Gives the value of one special function. Normalized weight-2 Eisenstein series. Use it when your problem needs this quantity.

**Call:** `=ELLIPTIC.EISENSTEIN_E2(tauRe, tauIm)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tauRe` | number | dimensionless | Real part of tau, the period ratio | Finite real part of the dimensionless period ratio. |
| `tauIm` | number | dimensionless | Imaginary part of tau, the period ratio | Finite imaginary part of the dimensionless period ratio, greater than zero. |

**Result:** a number, no unit unless the table above names one. 2 cells in one row: real part, imaginary part.

**Errors:** The function fails when: an input is outside its limits, or the result is a pole or has no finite value. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above.

**Example:**

```text
=ELLIPTIC.EISENSTEIN_E2(0.1,1.2)
0.989674053523  -0.00751703324292
```

**Method:** It evaluates this function of the library: normalized weight-2 Eisenstein series.

### `ELLIPTIC.NOME`

**In plain words:** Turns the parameter `m` into the nome `q`. You need it when you know `m` and must call a theta function.

**Call:** `=ELLIPTIC.NOME(m)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | number | dimensionless | Parameter m = k^2 (not the modulus k) | Finite dimensionless parameter m = k^2, in [0, 1]. |

**Result:** a number, no unit unless the table above names one. One number in one cell. A real number `q` from 0 to 1. The ends 0 and 1 give 0 and 1.

**Errors:** The function fails when: `m` is not a number from 0 to 1. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above.

**Example:**

```text
=ELLIPTIC.NOME(0.5)
0.0432139182638
```

**Method:** It uses a fast series for `m` up to one half, and the complementary parameter above that.

### `ELLIPTIC.PARAMETER_FROM_NOME`

**In plain words:** Turns the nome `q` back into the parameter `m`. You need it when you know `q` and must call a Jacobi function.

**Call:** `=ELLIPTIC.PARAMETER_FROM_NOME(q)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `q` | number | dimensionless | Nome q | Finite dimensionless nome q, in [0, 1]. |

**Result:** a number, no unit unless the table above names one. One number in one cell. A real number `m` from 0 to 1.

**Errors:** The function fails when: `q` is not a number from 0 to 1. It can fail when the iteration does not settle. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above.

**Example:**

```text
=ELLIPTIC.PARAMETER_FROM_NOME(0.04)
0.473428051496
```

**Method:** It uses a ratio of theta series, and then a few Newton steps (a repeated guess that gets better each time).

### `ELLIPTIC.THETA1`

**In plain words:** Tells you the value of the theta function number 1 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 1.

**Call:** `=ELLIPTIC.THETA1(zRe, zIm, qRe, qIm)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | number | radians | Real part of z | Finite real part of z, radians. |
| `zIm` | number | radians | Imaginary part of z | Finite imaginary part of z, radians. |
| `qRe` | number | dimensionless | Real part of the nome q | Finite real part of dimensionless q = exp(i pi tau), &#124;q&#124; <= 0.6. |
| `qIm` | number | dimensionless | Imaginary part of the nome q | Finite imaginary part of dimensionless q, &#124;q&#124; <= 0.6. |

**Result:** a number, no unit unless the table above names one. 2 cells in one row: real part, imaginary part. A complex number.

**Errors:** The function fails when: `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release). The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above. A nome with modulus above 0.6 gives `#VALUE!`: use a smaller `q`.

**Example:**

```text
=ELLIPTIC.THETA1(0.3,-0.2,0.1,0)
0.328593817073  -0.211874702862
```

**Method:** It adds the terms of its series until the next term is too small to matter.

### `ELLIPTIC.THETA2`

**In plain words:** Tells you the value of the theta function number 2 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 2.

**Call:** `=ELLIPTIC.THETA2(zRe, zIm, qRe, qIm)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | number | radians | Real part of z | Finite real part of z, radians. |
| `zIm` | number | radians | Imaginary part of z | Finite imaginary part of z, radians. |
| `qRe` | number | dimensionless | Real part of the nome q | Finite real part of dimensionless q = exp(i pi tau), &#124;q&#124; <= 0.6. |
| `qIm` | number | dimensionless | Imaginary part of the nome q | Finite imaginary part of dimensionless q, &#124;q&#124; <= 0.6. |

**Result:** a number, no unit unless the table above names one. 2 cells in one row: real part, imaginary part. A complex number.

**Errors:** The function fails when: `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release). The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above. A nome with modulus above 0.6 gives `#VALUE!`: use a smaller `q`.

**Example:**

```text
=ELLIPTIC.THETA2(0.3,-0.2,0.1,0)
1.10429898312  0.0725275317301
```

**Method:** It adds the terms of its series until the next term is too small to matter.

### `ELLIPTIC.THETA3`

**In plain words:** Tells you the value of the theta function number 3 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 3.

**Call:** `=ELLIPTIC.THETA3(zRe, zIm, qRe, qIm)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | number | radians | Real part of z | Finite real part of z, radians. |
| `zIm` | number | radians | Imaginary part of z | Finite imaginary part of z, radians. |
| `qRe` | number | dimensionless | Real part of the nome q | Finite real part of dimensionless q = exp(i pi tau), &#124;q&#124; <= 0.6. |
| `qIm` | number | dimensionless | Imaginary part of the nome q | Finite imaginary part of dimensionless q, &#124;q&#124; <= 0.6. |

**Result:** a number, no unit unless the table above names one. 2 cells in one row: real part, imaginary part. A complex number.

**Errors:** The function fails when: `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release). The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above. A nome with modulus above 0.6 gives `#VALUE!`: use a smaller `q`.

**Example:**

```text
=ELLIPTIC.THETA3(0.3,-0.2,0.1,0)
1.17854643132  0.0465511946764
```

**Method:** It adds the terms of its series until the next term is too small to matter.

### `ELLIPTIC.THETA4`

**In plain words:** Tells you the value of the theta function number 4 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 4.

**Call:** `=ELLIPTIC.THETA4(zRe, zIm, qRe, qIm)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | number | radians | Real part of z | Finite real part of z, radians. |
| `zIm` | number | radians | Imaginary part of z | Finite imaginary part of z, radians. |
| `qRe` | number | dimensionless | Real part of the nome q | Finite real part of dimensionless q = exp(i pi tau), &#124;q&#124; <= 0.6. |
| `qIm` | number | dimensionless | Imaginary part of the nome q | Finite imaginary part of dimensionless q, &#124;q&#124; <= 0.6. |

**Result:** a number, no unit unless the table above names one. 2 cells in one row: real part, imaginary part. A complex number.

**Errors:** The function fails when: `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release). The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above. A nome with modulus above 0.6 gives `#VALUE!`: use a smaller `q`.

**Example:**

```text
=ELLIPTIC.THETA4(0.3,-0.2,0.1,0)
0.821647420653  -0.0462200948812
```

**Method:** It adds the terms of its series until the next term is too small to matter.

### `ELLIPTIC.THETA1_PRIME`

**In plain words:** Gives the value of one special function. Derivative of Jacobi theta1 with respect to z. Use it when your problem needs this quantity.

**Call:** `=ELLIPTIC.THETA1_PRIME(zRe, zIm, qRe, qIm)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | number | radians | Real part of z | Finite real part of z, radians. |
| `zIm` | number | radians | Imaginary part of z | Finite imaginary part of z, radians. |
| `qRe` | number | dimensionless | Real part of the nome q | Finite real part of dimensionless q = exp(i pi tau), &#124;q&#124; <= 0.6. |
| `qIm` | number | dimensionless | Imaginary part of the nome q | Finite imaginary part of dimensionless q, &#124;q&#124; <= 0.6. |

**Result:** a number, no unit unless the table above names one. 2 cells in one row: real part, imaginary part.

**Errors:** The function fails when: an input is outside its limits, or the result is a pole or has no finite value. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above. A nome with modulus above 0.6 gives `#VALUE!`: use a smaller `q`.

**Example:**

```text
=ELLIPTIC.THETA1_PRIME(0.3,-0.2,0.1,0)
1.07114846349  0.0500972812401
```

**Method:** It evaluates this function of the library: derivative of Jacobi theta1 with respect to z.

### `ELLIPTIC.THETA2_PRIME`

**In plain words:** Gives the value of one special function. Derivative of Jacobi theta2 with respect to z. Use it when your problem needs this quantity.

**Call:** `=ELLIPTIC.THETA2_PRIME(zRe, zIm, qRe, qIm)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | number | radians | Real part of z | Finite real part of z, radians. |
| `zIm` | number | radians | Imaginary part of z | Finite imaginary part of z, radians. |
| `qRe` | number | dimensionless | Real part of the nome q | Finite real part of dimensionless q = exp(i pi tau), &#124;q&#124; <= 0.6. |
| `qIm` | number | dimensionless | Imaginary part of the nome q | Finite imaginary part of dimensionless q, &#124;q&#124; <= 0.6. |

**Result:** a number, no unit unless the table above names one. 2 cells in one row: real part, imaginary part.

**Errors:** The function fails when: an input is outside its limits, or the result is a pole or has no finite value. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above. A nome with modulus above 0.6 gives `#VALUE!`: use a smaller `q`.

**Example:**

```text
=ELLIPTIC.THETA2_PRIME(0.3,-0.2,0.1,0)
-0.370376260148  0.229678812772
```

**Method:** It evaluates this function of the library: derivative of Jacobi theta2 with respect to z.

### `ELLIPTIC.THETA3_PRIME`

**In plain words:** Gives the value of one special function. Derivative of Jacobi theta3 with respect to z. Use it when your problem needs this quantity.

**Call:** `=ELLIPTIC.THETA3_PRIME(zRe, zIm, qRe, qIm)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | number | radians | Real part of z | Finite real part of z, radians. |
| `zIm` | number | radians | Imaginary part of z | Finite imaginary part of z, radians. |
| `qRe` | number | dimensionless | Real part of the nome q | Finite real part of dimensionless q = exp(i pi tau), &#124;q&#124; <= 0.6. |
| `qIm` | number | dimensionless | Imaginary part of the nome q | Finite imaginary part of dimensionless q, &#124;q&#124; <= 0.6. |

**Result:** a number, no unit unless the table above names one. 2 cells in one row: real part, imaginary part.

**Errors:** The function fails when: an input is outside its limits, or the result is a pole or has no finite value. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above. A nome with modulus above 0.6 gives `#VALUE!`: use a smaller `q`.

**Example:**

```text
=ELLIPTIC.THETA3_PRIME(0.3,-0.2,0.1,0)
-0.245165005657  0.135860854913
```

**Method:** It evaluates this function of the library: derivative of Jacobi theta3 with respect to z.

### `ELLIPTIC.THETA4_PRIME`

**In plain words:** Gives the value of one special function. Derivative of Jacobi theta4 with respect to z. Use it when your problem needs this quantity.

**Call:** `=ELLIPTIC.THETA4_PRIME(zRe, zIm, qRe, qIm)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | number | radians | Real part of z | Finite real part of z, radians. |
| `zIm` | number | radians | Imaginary part of z | Finite imaginary part of z, radians. |
| `qRe` | number | dimensionless | Real part of the nome q | Finite real part of dimensionless q = exp(i pi tau), &#124;q&#124; <= 0.6. |
| `qIm` | number | dimensionless | Imaginary part of the nome q | Finite imaginary part of dimensionless q, &#124;q&#124; <= 0.6. |

**Result:** a number, no unit unless the table above names one. 2 cells in one row: real part, imaginary part.

**Errors:** The function fails when: an input is outside its limits, or the result is a pole or has no finite value. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above. A nome with modulus above 0.6 gives `#VALUE!`: use a smaller `q`.

**Example:**

```text
=ELLIPTIC.THETA4_PRIME(0.3,-0.2,0.1,0)
0.243170539025  -0.135345955570
```

**Method:** It evaluates this function of the library: derivative of Jacobi theta4 with respect to z.

### `ELLIPTIC.THETA_TAU`

**In plain words:** Gives the value of one special function. Four Jacobi theta values with continuous tau phase. Use it when your problem needs this quantity.

**Call:** `=ELLIPTIC.THETA_TAU(zRe, zIm, tauRe, tauIm)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | number | radians | Real part of z | Finite real part of z, radians. |
| `zIm` | number | radians | Imaginary part of z | Finite imaginary part of z, radians. |
| `tauRe` | number | dimensionless | Real part of tau, the period ratio | Finite real part of the dimensionless period ratio. |
| `tauIm` | number | dimensionless | Imaginary part of tau, the period ratio | Finite imaginary part of the dimensionless period ratio, greater than zero. |

**Result:** a number, no unit unless the table above names one. 8 cells in one row: theta1.re, theta1.im, theta2.re, theta2.im, theta3.re, theta3.im, theta4.re, theta4.im.

**Errors:** The function fails when: an input is outside its limits, or the result is a pole or has no finite value. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above.

**Example:**

```text
=ELLIPTIC.THETA_TAU(0.3,-0.2,0.1,1)
0.286159141056  -0.153800166002  0.882036242511  0.125270152742  1.06714203748  0.0428988302118  0.932849070108  -0.0428888327112
```

**Method:** It evaluates this function of the library: four Jacobi theta values with continuous tau phase.

### `ELLIPTIC.EISENSTEIN_E4`

**In plain words:** Tells you the Eisenstein series E4 at `tau`. You need it when you build the j-invariant or the shape of a lattice.

**Call:** `=ELLIPTIC.EISENSTEIN_E4(tauRe, tauIm)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tauRe` | number | dimensionless | Real part of tau, the period ratio | Finite real part of the dimensionless period ratio. |
| `tauIm` | number | dimensionless | Imaginary part of tau, the period ratio | Finite imaginary part of the dimensionless period ratio, greater than zero. |

**Result:** a number, no unit unless the table above names one. 2 cells in one row: real part, imaginary part. A complex number.

**Errors:** The function fails when: `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above.

**Example:**

```text
=ELLIPTIC.EISENSTEIN_E4(0.1,1.2)
1.10338489740  0.0755580232046
```

**Method:** It moves `tau` to the fundamental domain and sums the q-series.

### `ELLIPTIC.EISENSTEIN_E6`

**In plain words:** Tells you the Eisenstein series E6 at `tau`. You need it next to E4 for the shape of a lattice.

**Call:** `=ELLIPTIC.EISENSTEIN_E6(tauRe, tauIm)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tauRe` | number | dimensionless | Real part of tau, the period ratio | Finite real part of the dimensionless period ratio. |
| `tauIm` | number | dimensionless | Imaginary part of tau, the period ratio | Finite imaginary part of the dimensionless period ratio, greater than zero. |

**Result:** a number, no unit unless the table above names one. 2 cells in one row: real part, imaginary part. A complex number.

**Errors:** The function fails when: `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above.

**Example:**

```text
=ELLIPTIC.EISENSTEIN_E6(0.1,1.2)
0.781840910814  -0.161937104178
```

**Method:** It moves `tau` to the fundamental domain and sums the q-series.

### `ELLIPTIC.MODULAR_DISCRIMINANT`

**In plain words:** Tells you the modular discriminant at `tau`. It is zero nowhere in the upper half plane, so you can divide by it.

**Call:** `=ELLIPTIC.MODULAR_DISCRIMINANT(tauRe, tauIm)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tauRe` | number | dimensionless | Real part of tau, the period ratio | Finite real part of the dimensionless period ratio. |
| `tauIm` | number | dimensionless | Imaginary part of tau, the period ratio | Finite imaginary part of the dimensionless period ratio, greater than zero. |

**Result:** a number, no unit unless the table above names one. 2 cells in one row: real part, imaginary part. A complex number.

**Errors:** The function fails when: `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above.

**Example:**

```text
=ELLIPTIC.MODULAR_DISCRIMINANT(0.1,1.2)
0.000427879467431  0.000305991294075
```

**Method:** It moves `tau` to the fundamental domain and uses the q-product.

### `ELLIPTIC.KLEIN_J`

**In plain words:** Tells you the Klein j-invariant at `tau`. You need it to know if two lattices have the same shape: equal shapes give equal j.

**Call:** `=ELLIPTIC.KLEIN_J(tauRe, tauIm)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tauRe` | number | dimensionless | Real part of tau, the period ratio | Finite real part of the dimensionless period ratio. |
| `tauIm` | number | dimensionless | Imaginary part of tau, the period ratio | Finite imaginary part of the dimensionless period ratio, greater than zero. |

**Result:** a number, no unit unless the table above names one. 2 cells in one row: real part, imaginary part. A complex number. It is 1728 at `tau` = i.

**Errors:** The function fails when: `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above.

**Example:**

```text
=ELLIPTIC.KLEIN_J(0.1,1.2)
2352.65426118  -1038.50945325
```

**Method:** It joins E4 and the discriminant in the ratio E4 cubed over the discriminant.

### `ELLIPTIC.WEIERSTRASS_G2`

**In plain words:** Gives the value of one special function. Weierstrass invariant g2 of the lattice Z + Z tau. Use it when your problem needs this quantity.

**Call:** `=ELLIPTIC.WEIERSTRASS_G2(tauRe, tauIm)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tauRe` | number | dimensionless | Real part of tau, the period ratio | Finite real part of the dimensionless period ratio. |
| `tauIm` | number | dimensionless | Imaginary part of tau, the period ratio | Finite imaginary part of the dimensionless period ratio, greater than zero. |

**Result:** a number, no unit unless the table above names one. 2 cells in one row: real part, imaginary part.

**Errors:** The function fails when: an input is outside its limits, or the result is a pole or has no finite value. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above.

**Example:**

```text
=ELLIPTIC.WEIERSTRASS_G2(0.1,1.2)
143.306293222  9.81338448091
```

**Method:** It evaluates this function of the library: weierstrass invariant g2 of the lattice Z + Z tau.

### `ELLIPTIC.WEIERSTRASS_G3`

**In plain words:** Gives the value of one special function. Weierstrass invariant g3 of the lattice Z + Z tau. Use it when your problem needs this quantity.

**Call:** `=ELLIPTIC.WEIERSTRASS_G3(tauRe, tauIm)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tauRe` | number | dimensionless | Real part of tau, the period ratio | Finite real part of the dimensionless period ratio. |
| `tauIm` | number | dimensionless | Imaginary part of tau, the period ratio | Finite imaginary part of the dimensionless period ratio, greater than zero. |

**Result:** a number, no unit unless the table above names one. 2 cells in one row: real part, imaginary part.

**Errors:** The function fails when: an input is outside its limits, or the result is a pole or has no finite value. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above.

**Example:**

```text
=ELLIPTIC.WEIERSTRASS_G3(0.1,1.2)
222.712119334  -46.1287650357
```

**Method:** It evaluates this function of the library: weierstrass invariant g3 of the lattice Z + Z tau.

### `ELLIPTIC.WEIERSTRASS_P`

**In plain words:** Gives the value of one special function. Weierstrass p of the lattice Z + Z tau. Use it when your problem needs this quantity.

**Call:** `=ELLIPTIC.WEIERSTRASS_P(zRe, zIm, tauRe, tauIm)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | number | lattice units | Real part of z | Finite real part of z, dimensionless lattice units; away from lattice poles. |
| `zIm` | number | lattice units | Imaginary part of z | Finite imaginary part of z, dimensionless lattice units; away from lattice poles. |
| `tauRe` | number | dimensionless | Real part of tau, the period ratio | Finite real part of the dimensionless period ratio. |
| `tauIm` | number | dimensionless | Imaginary part of tau, the period ratio | Finite imaginary part of the dimensionless period ratio, greater than zero. |

**Result:** a number, no unit unless the table above names one. 2 cells in one row: real part, imaginary part.

**Errors:** The function fails when: an input is outside its limits, or the result is a pole or has no finite value. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above.

**Example:**

```text
=ELLIPTIC.WEIERSTRASS_P(0.3,0.2,0,1)
3.37210367374  -5.99141860046
```

**Method:** It evaluates this function of the library: weierstrass p of the lattice Z + Z tau.

### `ELLIPTIC.WEIERSTRASS_P_PRIME`

**In plain words:** Gives the value of one special function. Derivative of Weierstrass p with respect to z. Use it when your problem needs this quantity.

**Call:** `=ELLIPTIC.WEIERSTRASS_P_PRIME(zRe, zIm, tauRe, tauIm)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | number | lattice units | Real part of z | Finite real part of z, dimensionless lattice units; away from lattice poles. |
| `zIm` | number | lattice units | Imaginary part of z | Finite imaginary part of z, dimensionless lattice units; away from lattice poles. |
| `tauRe` | number | dimensionless | Real part of tau, the period ratio | Finite real part of the dimensionless period ratio. |
| `tauIm` | number | dimensionless | Imaginary part of tau, the period ratio | Finite imaginary part of the dimensionless period ratio, greater than zero. |

**Result:** a number, no unit unless the table above names one. 2 cells in one row: real part, imaginary part.

**Errors:** The function fails when: an input is outside its limits, or the result is a pole or has no finite value. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above.

**Example:**

```text
=ELLIPTIC.WEIERSTRASS_P_PRIME(0.3,0.2,0,1)
12.8227904536  45.8388881783
```

**Method:** It evaluates this function of the library: derivative of Weierstrass p with respect to z.

### `ELLIPTIC.WEIERSTRASS_ZETA`

**In plain words:** Gives the value of one special function. Weierstrass zeta of the lattice Z + Z tau. Use it when your problem needs this quantity.

**Call:** `=ELLIPTIC.WEIERSTRASS_ZETA(zRe, zIm, tauRe, tauIm)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | number | lattice units | Real part of z | Finite real part of z, dimensionless lattice units; away from lattice poles. |
| `zIm` | number | lattice units | Imaginary part of z | Finite imaginary part of z, dimensionless lattice units; away from lattice poles. |
| `tauRe` | number | dimensionless | Real part of tau, the period ratio | Finite real part of the dimensionless period ratio. |
| `tauIm` | number | dimensionless | Imaginary part of tau, the period ratio | Finite imaginary part of the dimensionless period ratio, greater than zero. |

**Result:** a number, no unit unless the table above names one. 2 cells in one row: real part, imaginary part.

**Errors:** The function fails when: an input is outside its limits, or the result is a pole or has no finite value. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above.

**Example:**

```text
=ELLIPTIC.WEIERSTRASS_ZETA(0.3,0.2,0,1)
2.33789552196  -1.68063825000
```

**Method:** It evaluates this function of the library: weierstrass zeta of the lattice Z + Z tau.

### `ELLIPTIC.WEIERSTRASS_SIGMA`

**In plain words:** Gives the value of one special function. Weierstrass sigma normalized by sigma(z) ~ z. Use it when your problem needs this quantity.

**Call:** `=ELLIPTIC.WEIERSTRASS_SIGMA(zRe, zIm, tauRe, tauIm)`

**Inputs:** one cell for each argument, in this order. Each cell holds one finite number.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | number | lattice units | Real part of z | Finite real part of z, dimensionless lattice units. |
| `zIm` | number | lattice units | Imaginary part of z | Finite imaginary part of z, dimensionless lattice units. |
| `tauRe` | number | dimensionless | Real part of tau, the period ratio | Finite real part of the dimensionless period ratio. |
| `tauIm` | number | dimensionless | Imaginary part of tau, the period ratio | Finite imaginary part of the dimensionless period ratio, greater than zero. |

**Result:** a number, no unit unless the table above names one. 2 cells in one row: real part, imaginary part.

**Errors:** The function fails when: an input is outside its limits, or the result is a pole or has no finite value. The cell shows `#NUM!` for an input outside its limits and for a pole. The cell shows `#VALUE!` when the library does not support the case or does not converge. Correct the input so that it fits the limits above.

**Example:**

```text
=ELLIPTIC.WEIERSTRASS_SIGMA(0.3,0.2,0,1)
0.304690685309  0.199057993611
```

**Method:** It evaluates this function of the library: weierstrass sigma normalized by sigma(z) ~ z.

### `ELLIPTIC.CURVE_DISCRIMINANT`

**In plain words:** Gives the exact discriminant of the curve y^2 = x^3 + A x + B. You need it to see if the curve is smooth: the value is not zero.

**Call:** `=ELLIPTIC.CURVE_DISCRIMINANT(a, b)`

**Inputs:** one cell for each argument, in this order. A whole number with more than 15 digits is text of digits: a cell number keeps only 15 digits.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | string | none | Whole number | Whole number, coefficient A; text if it has more than 15 digits. |
| `b` | string | none | Whole number | Whole number, coefficient B; text if it has more than 15 digits. |

**Result:** text. Exact discriminant -16 (4 A^3 + 27 B^2) of the curve y^2 = x^3 + A x + B. A result with more than 15 digits is text.

**Errors:** The cell shows `#NUM!` when A and B give a zero discriminant or a value outside the 64-bit range, and `#VALUE!` when an input is not a whole number (text of digits, or a number below 2^53).

**Example:**

```text
=ELLIPTIC.CURVE_DISCRIMINANT("-16","16")
151552
```

**Method:** It calls the function of the C library through the WebAssembly module. The add-in makes the work memory.

### `ELLIPTIC.CURVE_J_INVARIANT`

**In plain words:** Gives the j-invariant of the curve as a floating-point number. Two curves over the complex numbers are the same shape when their j-invariants are equal.

**Call:** `=ELLIPTIC.CURVE_J_INVARIANT(a, b)`

**Inputs:** one cell for each argument, in this order. A whole number with more than 15 digits is text of digits: a cell number keeps only 15 digits.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | string | none | Whole number | Whole number, coefficient A; text if it has more than 15 digits. |
| `b` | string | none | Whole number | Whole number, coefficient B; text if it has more than 15 digits. |

**Result:** a number. The j-invariant of the curve y^2 = x^3 + A x + B as a floating-point number.

**Errors:** The cell shows `#NUM!` when A and B give a zero discriminant or a value outside the 64-bit range, and `#VALUE!` when an input is not a whole number (text of digits, or a number below 2^53).

**Example:**

```text
=ELLIPTIC.CURVE_J_INVARIANT("-16","16")
2988.97297297
```

**Method:** It calls the function of the C library through the WebAssembly module. The add-in makes the work memory.

### `ELLIPTIC.CURVE_J_INVARIANT_FRACTION`

**In plain words:** Gives the j-invariant as a reduced fraction, so that no digit is lost.

**Call:** `=ELLIPTIC.CURVE_J_INVARIANT_FRACTION(a, b)`

**Inputs:** one cell for each argument, in this order. A whole number with more than 15 digits is text of digits: a cell number keeps only 15 digits.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | string | none | Whole number | Whole number, coefficient A; text if it has more than 15 digits. |
| `b` | string | none | Whole number | Whole number, coefficient B; text if it has more than 15 digits. |

**Result:** a block of text cells: see the example. The j-invariant of the curve y^2 = x^3 + A x + B as a reduced fraction. A result with more than 15 digits is text.

**Errors:** The cell shows `#NUM!` when A and B give a zero discriminant or a value outside the 64-bit range, and `#VALUE!` when an input is not a whole number (text of digits, or a number below 2^53).

**Example:**

```text
=ELLIPTIC.CURVE_J_INVARIANT_FRACTION("-16","16")
110592  37
```

**Method:** It calls the function of the C library through the WebAssembly module. The add-in makes the work memory.

### `ELLIPTIC.CURVE_IS_ON_CURVE`

**In plain words:** Tests if a point is on the curve modulo the prime p. You need it before you add points.

**Call:** `=ELLIPTIC.CURVE_IS_ON_CURVE(a, b, p, pt)`

**Inputs:** one cell for each argument, in this order. A whole number with more than 15 digits is text of digits: a cell number keeps only 15 digits.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | string | none | Whole number | Whole number, coefficient A; text if it has more than 15 digits. |
| `b` | string | none | Whole number | Whole number, coefficient B; text if it has more than 15 digits. |
| `p` | string | none | Prime modulus | Prime modulus, 5 <= p < 2^62; text if it has more than 15 digits. |
| `pt` | string | none | Point as text: "x y" for the coordinates x and y | Point as text: "x y" for the coordinates x and y, or "inf" for the point at infinity. |

**Result:** TRUE or FALSE. Tests if a point is on the curve y^2 = x^3 + A x + B over the prime field F_p.

**Errors:** The cell shows `#NUM!` when `p` is not a prime with 5 <= p < 2^62, when A and B give a zero discriminant, or for a number out of range. It shows `#VALUE!` when a number is not a whole number or a point is not text "x y" or "inf".

**Example:**

```text
=ELLIPTIC.CURVE_IS_ON_CURVE("1","1","7","0 1")
TRUE
```

**Method:** It calls the function of the C library through the WebAssembly module. The add-in makes the work memory.

### `ELLIPTIC.CURVE_NEG`

**In plain words:** Gives the negative of a point of the curve modulo p.

**Call:** `=ELLIPTIC.CURVE_NEG(a, b, p, pt)`

**Inputs:** one cell for each argument, in this order. A whole number with more than 15 digits is text of digits: a cell number keeps only 15 digits.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | string | none | Whole number | Whole number, coefficient A; text if it has more than 15 digits. |
| `b` | string | none | Whole number | Whole number, coefficient B; text if it has more than 15 digits. |
| `p` | string | none | Prime modulus | Prime modulus, 5 <= p < 2^62; text if it has more than 15 digits. |
| `pt` | string | none | Point as text: "x y" for the coordinates x and y | Point as text: "x y" for the coordinates x and y, or "inf" for the point at infinity. |

**Result:** text. The negative of a point of the curve over F_p. A result with more than 15 digits is text.

**Errors:** The cell shows `#NUM!` when `p` is not a prime with 5 <= p < 2^62, when A and B give a zero discriminant, or for a number out of range. It shows `#VALUE!` when a number is not a whole number or a point is not text "x y" or "inf".

**Example:**

```text
=ELLIPTIC.CURVE_NEG("1","1","7","0 1")
0 6
```

**Method:** It calls the function of the C library through the WebAssembly module. The add-in makes the work memory.

### `ELLIPTIC.CURVE_ADD`

**In plain words:** Adds two points of the curve modulo p. The point at infinity is the zero.

**Call:** `=ELLIPTIC.CURVE_ADD(a, b, p, p1, p2)`

**Inputs:** one cell for each argument, in this order. A whole number with more than 15 digits is text of digits: a cell number keeps only 15 digits.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | string | none | Whole number | Whole number, coefficient A; text if it has more than 15 digits. |
| `b` | string | none | Whole number | Whole number, coefficient B; text if it has more than 15 digits. |
| `p` | string | none | Prime modulus | Prime modulus, 5 <= p < 2^62; text if it has more than 15 digits. |
| `p1` | string | none | First point as text: "x y" | First point as text: "x y", or "inf" for the point at infinity. |
| `p2` | string | none | Second point as text: "x y" | Second point as text: "x y", or "inf" for the point at infinity. |

**Result:** text. The sum of two points of the curve over F_p. A result with more than 15 digits is text.

**Errors:** The cell shows `#NUM!` when `p` is not a prime with 5 <= p < 2^62, when A and B give a zero discriminant, or for a number out of range. It shows `#VALUE!` when a number is not a whole number or a point is not text "x y" or "inf".

**Example:**

```text
=ELLIPTIC.CURVE_ADD("1","1","101","0 1","0 1")
76 62
```

**Method:** It calls the function of the C library through the WebAssembly module. The add-in makes the work memory.

### `ELLIPTIC.CURVE_DOUBLE`

**In plain words:** Gives twice a point of the curve modulo p.

**Call:** `=ELLIPTIC.CURVE_DOUBLE(a, b, p, pt)`

**Inputs:** one cell for each argument, in this order. A whole number with more than 15 digits is text of digits: a cell number keeps only 15 digits.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | string | none | Whole number | Whole number, coefficient A; text if it has more than 15 digits. |
| `b` | string | none | Whole number | Whole number, coefficient B; text if it has more than 15 digits. |
| `p` | string | none | Prime modulus | Prime modulus, 5 <= p < 2^62; text if it has more than 15 digits. |
| `pt` | string | none | Point as text: "x y" for the coordinates x and y | Point as text: "x y" for the coordinates x and y, or "inf" for the point at infinity. |

**Result:** text. Twice a point of the curve over F_p. A result with more than 15 digits is text.

**Errors:** The cell shows `#NUM!` when `p` is not a prime with 5 <= p < 2^62, when A and B give a zero discriminant, or for a number out of range. It shows `#VALUE!` when a number is not a whole number or a point is not text "x y" or "inf".

**Example:**

```text
=ELLIPTIC.CURVE_DOUBLE("1","1","101","0 1")
76 62
```

**Method:** It calls the function of the C library through the WebAssembly module. The add-in makes the work memory.

### `ELLIPTIC.CURVE_SCALAR_MUL`

**In plain words:** Gives the point k P: a point added k times to itself, modulo p.

**Call:** `=ELLIPTIC.CURVE_SCALAR_MUL(a, b, p, pt, k)`

**Inputs:** one cell for each argument, in this order. A whole number with more than 15 digits is text of digits: a cell number keeps only 15 digits.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | string | none | Whole number | Whole number, coefficient A; text if it has more than 15 digits. |
| `b` | string | none | Whole number | Whole number, coefficient B; text if it has more than 15 digits. |
| `p` | string | none | Prime modulus | Prime modulus, 5 <= p < 2^62; text if it has more than 15 digits. |
| `pt` | string | none | Point as text: "x y" for the coordinates x and y | Point as text: "x y" for the coordinates x and y, or "inf" for the point at infinity. |
| `k` | string | none | Whole number multiplier | Whole number multiplier, 0 <= k < 2^64; text if it has more than 15 digits. |

**Result:** text. The point k P of the curve over F_p, for a point P and a whole number k. A result with more than 15 digits is text.

**Errors:** The cell shows `#NUM!` when `p` is not a prime with 5 <= p < 2^62, when A and B give a zero discriminant, or for a number out of range. It shows `#VALUE!` when a number is not a whole number or a point is not text "x y" or "inf".

**Example:**

```text
=ELLIPTIC.CURVE_SCALAR_MUL("1","1","101","0 1","2")
76 62
```

**Method:** It calls the function of the C library through the WebAssembly module. The add-in makes the work memory.

### `ELLIPTIC.CURVE_POINT_COUNT`

**In plain words:** Counts the points of the curve modulo the prime p, with the point at infinity. It uses the Legendre sum for p up to 4096 and baby steps and giant steps above that.

**Call:** `=ELLIPTIC.CURVE_POINT_COUNT(a, b, p)`

**Inputs:** one cell for each argument, in this order. A whole number with more than 15 digits is text of digits: a cell number keeps only 15 digits.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | string | none | Whole number | Whole number, coefficient A; text if it has more than 15 digits. |
| `b` | string | none | Whole number | Whole number, coefficient B; text if it has more than 15 digits. |
| `p` | string | none | Prime modulus | Prime modulus, 5 <= p < 2^62; text if it has more than 15 digits. |

**Result:** text. The number of points of the curve over F_p; the method follows the size of p. A result with more than 15 digits is text.

**Errors:** The cell shows `#NUM!` when `p` is not a prime with 5 <= p < 2^62, when A and B give a zero discriminant, or for a number out of range. It shows `#VALUE!` when a number is not a whole number or a point is not text "x y" or "inf".

**Example:**

```text
=ELLIPTIC.CURVE_POINT_COUNT("-16","16","5")
8
```

**Method:** It calls the function of the C library through the WebAssembly module. The add-in makes the work memory.

### `ELLIPTIC.CURVE_POINT_COUNT_LEGENDRE`

**In plain words:** Counts the points of the curve modulo p by the Legendre sum. Use it for small p.

**Call:** `=ELLIPTIC.CURVE_POINT_COUNT_LEGENDRE(a, b, p)`

**Inputs:** one cell for each argument, in this order. A whole number with more than 15 digits is text of digits: a cell number keeps only 15 digits.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | string | none | Whole number | Whole number, coefficient A; text if it has more than 15 digits. |
| `b` | string | none | Whole number | Whole number, coefficient B; text if it has more than 15 digits. |
| `p` | string | none | Prime modulus | Prime modulus, 5 <= p < 2^62; text if it has more than 15 digits. |

**Result:** text. The number of points of the curve over F_p by the Legendre sum (use it for small p). A result with more than 15 digits is text.

**Errors:** The cell shows `#NUM!` when `p` is not a prime with 5 <= p < 2^62, when A and B give a zero discriminant, or for a number out of range. It shows `#VALUE!` when a number is not a whole number or a point is not text "x y" or "inf".

**Example:**

```text
=ELLIPTIC.CURVE_POINT_COUNT_LEGENDRE("-16","16","101")
99
```

**Method:** It calls the function of the C library through the WebAssembly module. The add-in makes the work memory.

### `ELLIPTIC.CURVE_POINT_COUNT_BSGS`

**In plain words:** Counts the points of the curve modulo p by baby steps and giant steps. It can fail with `#VALUE!` for a very small p.

**Call:** `=ELLIPTIC.CURVE_POINT_COUNT_BSGS(a, b, p)`

**Inputs:** one cell for each argument, in this order. A whole number with more than 15 digits is text of digits: a cell number keeps only 15 digits.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | string | none | Whole number | Whole number, coefficient A; text if it has more than 15 digits. |
| `b` | string | none | Whole number | Whole number, coefficient B; text if it has more than 15 digits. |
| `p` | string | none | Prime modulus | Prime modulus, 5 <= p < 2^62; text if it has more than 15 digits. |

**Result:** text. The number of points of the curve over F_p by baby steps and giant steps. A result with more than 15 digits is text.

**Errors:** The cell shows `#NUM!` when `p` is not a prime with 5 <= p < 2^62, when A and B give a zero discriminant, or for a number out of range. It shows `#VALUE!` when a number is not a whole number or a point is not text "x y" or "inf".

**Example:**

```text
=ELLIPTIC.CURVE_POINT_COUNT_BSGS("-16","16","101")
99
```

**Method:** It calls the function of the C library through the WebAssembly module. The add-in makes the work memory.

### `ELLIPTIC.CURVE_POINT_COUNT_WORK_LEN`

**In plain words:** Gives the number of work values that the point count needs for p. The add-in makes this memory; you do not give it.

**Call:** `=ELLIPTIC.CURVE_POINT_COUNT_WORK_LEN(p)`

**Inputs:** one cell for each argument, in this order. A whole number with more than 15 digits is text of digits: a cell number keeps only 15 digits.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | string | none | Prime modulus | Prime modulus, 5 <= p < 2^62; text if it has more than 15 digits. |

**Result:** a number. The number of 64-bit work values that the point count of the prime p uses; the add-in makes this memory.

**Errors:** The cell shows `#NUM!` when the whole number is out of range, and `#VALUE!` when it is not a whole number.

**Example:**

```text
=ELLIPTIC.CURVE_POINT_COUNT_WORK_LEN("101")
4.00000000000
```

**Method:** It calls the function of the C library through the WebAssembly module. The add-in makes the work memory.

### `ELLIPTIC.CURVE_IS_PRIME`

**In plain words:** Tests if a whole number below 2^64 is prime. The test is exact.

**Call:** `=ELLIPTIC.CURVE_IS_PRIME(n)`

**Inputs:** one cell for each argument, in this order. A whole number with more than 15 digits is text of digits: a cell number keeps only 15 digits.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | string | none | Whole number | Whole number, 0 <= n < 2^64; text if it has more than 15 digits. |

**Result:** TRUE or FALSE. Tests if a whole number below 2^64 is prime.

**Errors:** The cell shows `#NUM!` when the whole number is out of range, and `#VALUE!` when it is not a whole number.

**Example:**

```text
=ELLIPTIC.CURVE_IS_PRIME("4611686018427387847")
TRUE
```

**Method:** It calls the function of the C library through the WebAssembly module. The add-in makes the work memory.

### `ELLIPTIC.FROBENIUS_TRACE`

**In plain words:** Gives a_p = p + 1 - count, the Frobenius trace, and checks the Hasse bound |a_p| <= 2 sqrt p.

**Call:** `=ELLIPTIC.FROBENIUS_TRACE(p, count)`

**Inputs:** one cell for each argument, in this order. A whole number with more than 15 digits is text of digits: a cell number keeps only 15 digits.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | string | none | Prime p | Prime p; text if it has more than 15 digits. |
| `count` | string | none | Number of points of the curve over F_p | Number of points of the curve over F_p; text if it has more than 15 digits. |

**Result:** text. The Frobenius trace a_p = p + 1 - count; the Hasse bound is checked. A result with more than 15 digits is text.

**Errors:** The cell shows `#NUM!` when `p` is not a prime or the count breaks the Hasse bound.

**Example:**

```text
=ELLIPTIC.FROBENIUS_TRACE("5","8")
-2
```

**Method:** It calls the function of the C library through the WebAssembly module. The add-in makes the work memory.

### `ELLIPTIC.SATO_TATE_ANGLE`

**In plain words:** Gives the Sato-Tate angle acos(a_p / (2 sqrt p)) of a trace.

**Call:** `=ELLIPTIC.SATO_TATE_ANGLE(aP, p)`

**Inputs:** one cell for each argument, in this order. A whole number with more than 15 digits is text of digits: a cell number keeps only 15 digits.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `aP` | string | none | Frobenius trace a_p | Frobenius trace a_p, a whole number with |a_p| <= 2 sqrt p. |
| `p` | string | none | Prime p | Prime p; text if it has more than 15 digits. |

**Result:** a number. The Sato-Tate angle acos(a_p / (2 sqrt p)).

**Errors:** The cell shows `#NUM!` when `p` is not a prime or |a_p| is above 2 sqrt p. It shows `#VALUE!` when an input is not valid.

**Example:**

```text
=ELLIPTIC.SATO_TATE_ANGLE("-2","5")
2.03444393580
```

**Method:** It calls the function of the C library through the WebAssembly module. The add-in makes the work memory.

### `ELLIPTIC.EULER_FACTOR`

**In plain words:** Gives the Euler factor of the L-series at the prime p and the number s.

**Call:** `=ELLIPTIC.EULER_FACTOR(aP, p, good, s)`

**Inputs:** one cell for each argument, in this order. A whole number with more than 15 digits is text of digits: a cell number keeps only 15 digits.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `aP` | string | none | Frobenius trace a_p | Frobenius trace a_p, a whole number with |a_p| <= 2 sqrt p. |
| `p` | string | none | Prime p | Prime p; text if it has more than 15 digits. |
| `good` | boolean | none | TRUE for a prime of good reduction | TRUE for a prime of good reduction, FALSE for a bad prime (1 and 0 are read as TRUE and FALSE). |
| `s` | number | dimensionless | Finite real number s | Finite real number s, dimensionless. |

**Result:** a number. The Euler factor of the L-series at the prime p and the real number s.

**Errors:** The cell shows `#NUM!` when `p` is not a prime or |a_p| is above 2 sqrt p. It shows `#VALUE!` when an input is not valid.

**Example:**

```text
=ELLIPTIC.EULER_FACTOR("-2","5",TRUE,2)
0.919117647059
```

**Method:** It calls the function of the C library through the WebAssembly module. The add-in makes the work memory.

### `ELLIPTIC.L_COEFFICIENTS`

**In plain words:** Gives the coefficients a(1) to a(n) of the L-series from the traces a_p. Row i of the lists is the number n = i + 1.

**Call:** `=ELLIPTIC.L_COEFFICIENTS(ap, bad)`

**Inputs:** one cell for each argument, in this order. A whole number with more than 15 digits is text of digits: a cell number keeps only 15 digits.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `ap` | string (range or text list) | none | Range or text list of whole numbers: the trace a_p at the prime n | Range or text list of whole numbers: the trace a_p at the prime n, and any value at other n. |
| `bad` | number (range or text list) | none | Range or text list of 0 or 1 with the same length: 1 where n is a bad prime | Range or text list of 0 or 1 with the same length: 1 where n is a bad prime. |

**Result:** a block of text cells: see the example. The coefficients a(1) to a(n) of the L-series from the traces. Index i of each list is the number n = i + 1. A result with more than 15 digits is text.

**Errors:** The cell shows `#NUM!` when a coefficient, `s`, the conductor or the root number is invalid (the root number is 1 or -1), and `#VALUE!` when a list holds a value that is not a whole number.

**Example:**

```text
=ELLIPTIC.L_COEFFICIENTS("0 -2 -1 0 1","0 0 0 0 0")
1; -2; -1; 2; 1
```

**Method:** It calls the function of the C library through the WebAssembly module. The add-in makes the work memory.

### `ELLIPTIC.L_SERIES`

**In plain words:** Adds the terms a(n) n^(-s) of the L-series for the given coefficients.

**Call:** `=ELLIPTIC.L_SERIES(coeffs, s)`

**Inputs:** one cell for each argument, in this order. A whole number with more than 15 digits is text of digits: a cell number keeps only 15 digits.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coeffs` | string (range or text list) | none | Range or text list of the whole-number coefficients a(1) to a(n) | Range or text list of the whole-number coefficients a(1) to a(n). |
| `s` | number | dimensionless | Finite real number s | Finite real number s, dimensionless; a bound of the rest is known for s above 11/6. |

**Result:** a number. The partial sum of a(n) n^(-s) of the L-series.

**Errors:** The cell shows `#NUM!` when a coefficient, `s`, the conductor or the root number is invalid (the root number is 1 or -1), and `#VALUE!` when a list holds a value that is not a whole number.

**Example:**

```text
=ELLIPTIC.L_SERIES("1 -2 -1 2 1",3)
0.752212962963
```

**Method:** It calls the function of the C library through the WebAssembly module. The add-in makes the work memory.

### `ELLIPTIC.L_SERIES_TAIL_BOUND`

**In plain words:** Gives a bound of the terms that the sum of `ELLIPTIC.L_SERIES` leaves out.

**Call:** `=ELLIPTIC.L_SERIES_TAIL_BOUND(coeffs, s)`

**Inputs:** one cell for each argument, in this order. A whole number with more than 15 digits is text of digits: a cell number keeps only 15 digits.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coeffs` | string (range or text list) | none | Range or text list of the whole-number coefficients a(1) to a(n) | Range or text list of the whole-number coefficients a(1) to a(n). |
| `s` | number | dimensionless | Finite real number s | Finite real number s, dimensionless; a bound is known only for s above 11/6. |

**Result:** a number. A bound of the rest of the L-series sum for the same inputs.

**Errors:** The cell shows `#N/A` when no bound is known (for the sum, s is not above 11/6). It shows `#NUM!` for an invalid input.

**Example:**

```text
=ELLIPTIC.L_SERIES_TAIL_BOUND("1 -2 -1 2 1",3)
0.201887265712
```

**Method:** It calls the function of the C library through the WebAssembly module. The add-in makes the work memory.

### `ELLIPTIC.L_VALUE_AT_1`

**In plain words:** Gives L(E, 1) from the coefficients, the conductor N and the root number w: (1 + w) times the sum of a(n) / n exp(-2 pi n / sqrt N).

**Call:** `=ELLIPTIC.L_VALUE_AT_1(coeffs, conductor, rootNumber)`

**Inputs:** one cell for each argument, in this order. A whole number with more than 15 digits is text of digits: a cell number keeps only 15 digits.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coeffs` | string (range or text list) | none | Range or text list of the whole-number coefficients a(1) to a(n) | Range or text list of the whole-number coefficients a(1) to a(n). |
| `conductor` | string | none | Conductor N of the curve | Conductor N of the curve, a whole number above 0; text if it has more than 15 digits. |
| `rootNumber` | number | none | Root number w of the curve: 1 or -1 | Root number w of the curve: 1 or -1. |

**Result:** a number. The value L(E, 1) of the L-series at 1 from the coefficients, the conductor and the root number.

**Errors:** The cell shows `#NUM!` when a coefficient, `s`, the conductor or the root number is invalid (the root number is 1 or -1), and `#VALUE!` when a list holds a value that is not a whole number.

**Example:**

```text
=ELLIPTIC.L_VALUE_AT_1("1 -2 -1 2 1","11",1)
0.253835159037
```

**Method:** It calls the function of the C library through the WebAssembly module. The add-in makes the work memory.

### `ELLIPTIC.L_VALUE_AT_1_TAIL_BOUND`

**In plain words:** Gives a bound of the terms that the sum of `ELLIPTIC.L_VALUE_AT_1` leaves out.

**Call:** `=ELLIPTIC.L_VALUE_AT_1_TAIL_BOUND(coeffs, conductor, rootNumber)`

**Inputs:** one cell for each argument, in this order. A whole number with more than 15 digits is text of digits: a cell number keeps only 15 digits.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coeffs` | string (range or text list) | none | Range or text list of the whole-number coefficients a(1) to a(n) | Range or text list of the whole-number coefficients a(1) to a(n). |
| `conductor` | string | none | Conductor N of the curve | Conductor N of the curve, a whole number above 0; text if it has more than 15 digits. |
| `rootNumber` | number | none | Root number w of the curve: 1 or -1 | Root number w of the curve: 1 or -1. |

**Result:** a number. A bound of the rest of the sum for L(E, 1) with the same inputs.

**Errors:** The cell shows `#N/A` when no bound is known (for the sum, s is not above 11/6). It shows `#NUM!` for an invalid input.

**Example:**

```text
=ELLIPTIC.L_VALUE_AT_1_TAIL_BOUND("1 -2 -1 2 1","11",1)
0.0000544937256837
```

**Method:** It calls the function of the C library through the WebAssembly module. The add-in makes the work memory.

## Functions not offered

- `AUTOMORPHY_FACTOR` is not in this add-in. It needs a `Reduced` value from `REDUCE_TAU` (the matrix entries and `eta_root`), and a cell cannot hold that value. Use `REDUCE_TAU` to get the matrix, and compute `c * tau + d` in your own cells.

## Errors

A formula that fails shows an Excel error in its cell.

| Cause | Excel cell | What to do |
| --- | --- | --- |
| An input is not finite, or is outside its limits (`invalid_input`) | `#NUM!` | Correct the input. |
| The result is a pole or is not finite (`no_value`) | `#NUM!` | Change the input away from the pole. |
| The library does not support the case, for example a nome with modulus above 0.6 (`unsupported`) | `#VALUE!` | Use a supported input. |
| The iteration does not settle (`no_convergence`) | `#VALUE!` | Change the input slightly. |
| The add-in call failed (`bad_call`) | `#VALUE!` | Reload the add-in. |

Hover over an error cell to read `input <name>: <reason>`. For example, `=ELLIPTIC.ELLIPK(2)` gives `#NUM!` with `input m: outside the domain of the function`. `=ELLIPTIC.THETA3(0,0,0.7,0)` gives `#VALUE!` because this valid nome is not supported. The XLL shows no hover text.

## Number types

- Excel uses double precision (`f64`). The add-in has no single precision (`f32`).
- A complex input uses two arguments: real part, then imaginary part.
- A complex result uses two cells: real part, then imaginary part. A function with several results fills one row. Leave the cells to the right empty. `REDUCE_TAU` gives an integer `eta_root` from 0 to 23 in its last cell.
- The add-in keeps every bit of the Rust result. Excel can show fewer digits than the cell holds. Use a number format with more decimal places to see more.
- `KLEIN_J` gives j with j(i) = 1728. Theta functions with a nome use `q = exp(i pi tau)` and need modulus at most 0.6. `THETA_TAU` takes `tau` directly. Modular series use `exp(2 pi i tau)`. The Weierstrass lattice is `Z + Z tau`. `WEIERSTRASS_SIGMA` is scaled so that sigma(z) is close to z.

## Uncertain numbers

See the [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/guide/numbers-with-an-uncertainty.md) for an example in each language.

Existing formulas do not change. This section is for a person who measures the inputs and wants a standard deviation (`std_dev`) for the result.

A plain formula and the `_U` formula side by side (the standard deviation of `m` is 0.01):

```text
=ELLIPTIC.ELLIPK(0.5)           | 1.85407467730
=ELLIPTIC.ELLIPK_U(0.5,0.01)    | 1.85407467730  0.00847213085  (empty note)
```

- The same name cannot work, because a cell holds one number. The uncertain function has the suffix `_U` at the end of the name.
- The arguments are the inputs in the order of the plain function, then one standard deviation for each input in the same order. A standard deviation has the unit of its input. An empty standard deviation cell counts as 0 (the input is exact).
- The result is a row of three cells: value, `std_dev`, note. A function with more than one output (`JACOBI_SN_CN_DN` and `JACOBI_SN_CN_DN_ANY_M`) gives one row for each output. The value has the same bits as the plain result.
- The note cell is empty, or holds the text `near_limit: input m is within 2 standard deviations of its limit`. The result is complete in that case. A nominal value outside the range is an error, as in the plain formula.
- An output that is not available (the formula changes at the nominal point, and the step is larger than 1 % of the `std_dev`) has `#N/A` in the first two cells and the reason in the note cell.
- A standard deviation that is negative, infinite or not a number gives `#NUM!` or `#VALUE!` with a text that names `std_dev`.
- Inputs count as independent. The Office add-in shows the reason in the hover text of the error cell. The XLL shows no hover text.

Functions with a `_U` form: `ELLIPTIC.ELLIPK_U`, `ELLIPTIC.ELLIPE_U`, `ELLIPTIC.CARLSON_RF_U`, `ELLIPTIC.CARLSON_RD_U`, `ELLIPTIC.CARLSON_RC_U`, `ELLIPTIC.ELLIPF_U`, `ELLIPTIC.ELLIPE_INCOMPLETE_U`, `ELLIPTIC.CARLSON_RJ_U`, `ELLIPTIC.CARLSON_RG_U`, `ELLIPTIC.ELLIPPI_U`, `ELLIPTIC.ELLIPPI_INCOMPLETE_U`, `ELLIPTIC.JACOBI_SN_CN_DN_U`, `ELLIPTIC.JACOBI_SN_U`, `ELLIPTIC.JACOBI_CN_U`, `ELLIPTIC.JACOBI_DN_U`, `ELLIPTIC.JACOBI_SN_CN_DN_ANY_M_U`, `ELLIPTIC.JACOBI_SN_ANY_M_U`, `ELLIPTIC.JACOBI_CN_ANY_M_U`, `ELLIPTIC.JACOBI_DN_ANY_M_U`, `ELLIPTIC.JACOBI_AM_U`, `ELLIPTIC.JACOBI_ARCSN_U`, `ELLIPTIC.JACOBI_ARCCN_U`, `ELLIPTIC.JACOBI_ARCDN_U`, `ELLIPTIC.JACOBI_EPSILON_U`, `ELLIPTIC.JACOBI_ZETA_U`, `ELLIPTIC.NOME_U`, `ELLIPTIC.PARAMETER_FROM_NOME_U`.

Not in scope: the functions that take a complex number (`JACOBI_*_COMPLEX`, `THETA1` to `THETA4`, `THETA*_PRIME`, `THETA_TAU`, `DEDEKIND_ETA`, `EISENSTEIN_E2`, `EISENSTEIN_E4`, `EISENSTEIN_E6`, `MODULAR_DISCRIMINANT`, `KLEIN_J`, `WEIERSTRASS_*`) and `REDUCE_TAU`. This library has real inputs only for uncertain numbers; see the scope page `docs/uncertainty-scope.md`. Every function that is in scope and that Excel has today has a `_U` form.

## Accuracy

The library was compared with high-precision reference values (mpmath at 60 digits), with scipy where it has the function, and with math identities. The report gives, for each function, the number of rows, the number of error cases and the value `worst`. The report value `worst` is the measured error divided by `eps * scale`. It is not a guarantee of relative error. The Excel add-in returns the same bits as the Rust core. A test replays each reference row through the add-in code and compares every bit. The full [validation report](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/validation-report.json) lists each function that has reference rows.

## Release notes

The Excel add-ins have no release of their own yet. Newest first:

- **Unreleased:** The Office add-in and the XLL are in this repository. They are in no package registry. Build them from a checkout, as the Install section says. This page has a section for each function.
- **0.1.1 and 0.1.0:** No Excel release. The Rust library that the add-ins call came out in these versions.

See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/CHANGELOG.md).

## Help

Questions and faults: open an issue at the [issues page](https://github.com/ricemath/ricemath-elliptic-modular/issues).

## Technical notes

This part is for people who maintain the add-in.

### Status
The Office.js chain is complete: custom functions, error mapping, fixture replay,
generated metadata, shared runtime, build, and this checked example. Nothing is
published to AppSource or npm. The native XLL chain follows; this add-in does not
provide an XLL.

### How it works
[`excel/src/functions.html`](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/excel/src/functions.html) is the shared runtime
page. It loads Office.js and `register.js`. On `Office.onReady`, the registration
module fetches `ricemath_elliptic_modular_wasm.wasm`, calls `load` and `setEngine`,
sets the `CustomFunctions.Error` factory, and associates every function ID.
Each custom function calls the wrapper's `f64` member. The wrapper preserves the
Rust result bits; the Excel layer arranges complex and tuple results into rows.
Spreadsheet display formatting can show fewer digits.

The manifest selects namespace `ELLIPTIC` and points to the page, script, and
[`excel/generated/functions.json`](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/excel/generated/functions.json). The JSON
is generated from JSDoc in `excel/src/`; never edit it by hand. Check it with
`node excel/tools/addin.mjs functions-json --check`. After an authorized function
change, `node excel/tools/addin.mjs functions-json` regenerates it. The Rust
`wasm/` crate calls the core crate using its C ABI and shared error details;
there are no JavaScript math imports. The add-in has no runtime npm dependency.

### Build and sideload
Owner steps (not run by the gate): install and trust a local HTTPS certificate,
serve the built directory, and sideload in an Excel host that supports custom
functions and SharedRuntime 1.1. No hosted add-in is provided. All manifest URLs
under `https://localhost:3000` are placeholders for the owner's local HTTPS
server; replace them for an authorized hosted deployment.

From the repository root, with Node 22 or later and the host tools on PATH:

```sh
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-elliptic-modular-wasm --target wasm32-unknown-unknown
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_elliptic_modular_wasm.wasm target/wasm/elliptic-modular.wasm
node excel/tools/addin.mjs build target/excel/dist
```

The owner installs `wasm32-unknown-unknown` once with
`rustup target add wasm32-unknown-unknown`. The gate also builds the add-in as an
offline check, but never serves or sideloads it.

1. Serve **the root `target/excel/dist`** over HTTPS on `localhost:3000`, with
   JavaScript and wasm MIME types. Keep its directory layout: the manifest page
   URL is `https://localhost:3000/excel/src/functions.html`, not `/functions.html`.
2. In Excel, use **Insert > Add-ins > Upload My Add-in** and choose
   `target/excel/dist/excel/manifest.xml`. The owner checks host support and local
   certificate trust if this upload option is unavailable.
3. Enter `=ELLIPTIC.ELLIPK(0.5)` and try the spilling formulas below after runtime
   initialization. The build includes rewritten JavaScript imports, the wrapper,
   metadata, manifest, page, and wasm module.

The online `office-addin-manifest validate target/excel/dist/excel/manifest.xml`
command is a separate owner check, after installing that tool. It is not an
offline gate step and was not run for this document. The local manifest check
validates XML structure, namespace, version, and resource references; it does not
replace the online validation or an actual Excel sideload check.

### Lint and tests
Install host tools outside the repository (owner setup, never in the gate):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

Set `RICEMATH_JS_TOOLS` to use another host tool prefix. The default is
`~/.local/share/ricemath-js-tools`. The add-in uses erasable TypeScript, strict
checking, typed callbacks, and explicit function return types. A necessary lint
exception must have the form
`// eslint-disable-next-line <rule> -- <reason>`; do not disable a whole file.

Run `nice -n 10 tools/gate.sh` from the checkout. Its Excel steps are:

- `functions-json --check`: generated metadata agrees with the JSDoc.
- `tsc -p excel/tsconfig.json --noEmit` and the strict Node-test type check.
- `eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests`
  and `prettier --config excel/package.json --check excel`, plus exception checks.
- `node excel/tools/addin.mjs check-manifest`: local manifest validation.
- `node --experimental-strip-types --test excel/tests/*.test.ts`: every Node
  test, including the checked example, registration, dispatch and fixture replay.
- `node excel/tools/addin.mjs build target/excel/dist`: offline add-in build.

The earlier wasm gate step supplies `target/wasm/elliptic-modular.wasm` and
native `target/wasm/fixture_results.tsv`. The Node step sets
`RICEMATH_ELLIPTIC_MODULAR_WASM` and `RICEMATH_ELLIPTIC_MODULAR_RESULTS` to their
absolute paths. Fixture replay compares every bound f64 result bit and error
with native Rust output; it uses generated reference fixtures without changing
them. The full gate ends with `GATE GREEN` on success.

For the focused documentation checks, after building the wasm module:

```sh
RICEMATH_ELLIPTIC_MODULAR_WASM="$PWD/target/wasm/elliptic-modular.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

`docs.test.ts` runs the example, compares its output line by line with this
page, and compares the embedded source byte for byte. It checks every metadata
ID and the required sections. Mutation checks change each output line in memory
and verify that failure names the document line; missing and extra output also
fail. Each test runs in under a minute, without Excel.

### Example
Run the [source](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/excel/examples/example.ts) from the repository root:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/elliptic-modular.wasm
```

The table in Quick start shows five formulas from different modules and two error cells, with
hover messages in parentheses. Numbers use 12 significant digits for readable
output; the underlying calls use double precision. Each array occupies adjacent
cells from left to right. This Node example loads the same wasm module and calls
`setEngine`; it does not evaluate formula text or start Excel.

The complete source follows:

```ts
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/elliptic-modular.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import { dedekind_eta, ellipk, jacobi_sn_cn_dn, nome, theta3 } from "../src/functions.ts";

const wasm = process.argv[2];
if (!wasm)
  throw new Error("Usage: node --experimental-strip-types excel/examples/example.ts <module.wasm>");
setEngine(await load(await readFile(wasm)));
setErrorFactory((code, message): Error => {
  const error = new Error(message);
  error.name = code;
  return error;
});

function cell(fn: () => number | number[][]): string {
  try {
    const result = fn();
    if (typeof result === "number") return result.toPrecision(12);
    return result
      .map((row: number[]): string =>
        row.map((value: number): string => value.toPrecision(12)).join("  "),
      )
      .join("; ");
  } catch (error) {
    if (!(error instanceof Error) || !["#NUM!", "#VALUE!"].includes(error.name)) throw error;
    return `${error.name} (${error.message})`;
  }
}

const rows: readonly [string, () => number | number[][]][] = [
  ["=ELLIPTIC.ELLIPK(0.5)", (): number => ellipk(0.5)],
  ["=ELLIPTIC.NOME(0.5)", (): number => nome(0.5)],
  ["=ELLIPTIC.JACOBI_SN_CN_DN(0.3,0.5)", (): number[][] => jacobi_sn_cn_dn(0.3, 0.5)],
  ["=ELLIPTIC.THETA3(0.3,-0.2,0.1,0)", (): number[][] => theta3(0.3, -0.2, 0.1, 0)],
  ["=ELLIPTIC.DEDEKIND_ETA(0,1)", (): number[][] => dedekind_eta(0, 1)],
  ["=ELLIPTIC.ELLIPK(2)", (): number => ellipk(2)],
  ["=ELLIPTIC.THETA3(0,0,0.7,0)", (): number[][] => theta3(0, 0, 0.7, 0)],
];
console.log(`${"Formula".padEnd(38)} | Cells (left to right; error hover message)`);
for (const [formula, fn] of rows) console.log(`${formula.padEnd(38)} | ${cell(fn)}`);
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Curves over a prime field

The curve functions `ELLIPTIC.CURVE_*`, `ELLIPTIC.FROBENIUS_TRACE`, `ELLIPTIC.SATO_TATE_ANGLE`, `ELLIPTIC.EULER_FACTOR`, `ELLIPTIC.L_COEFFICIENTS`, `ELLIPTIC.L_SERIES` and `ELLIPTIC.L_VALUE_AT_1` are in this add-in. Each is a section of the list above. They work on the curve y^2 = x^3 + A x + B with whole-number A and B, modulo a prime p with 5 <= p < 2^62.

- A 64-bit whole number keeps every digit only as text. Write it as text of digits; a cell number is read only up to 15 digits. Counts, traces and point coordinates come back as text.
- A point is text: `"x y"` for the coordinates, or `"inf"` for the point at infinity.
- A list of traces or coefficients is a range, or one text with numbers split by a space.
- A function returns a sum and a bound of its rest in two functions: `ELLIPTIC.L_SERIES` and `ELLIPTIC.L_SERIES_TAIL_BOUND`, `ELLIPTIC.L_VALUE_AT_1` and `ELLIPTIC.L_VALUE_AT_1_TAIL_BOUND`. A cell cannot hold an infinite bound, so the bound function shows `#N/A` when none is known.
- A function that takes the work memory in C does not take it here: the module makes it.
- These functions are not constant time: do not use them for cryptography.

