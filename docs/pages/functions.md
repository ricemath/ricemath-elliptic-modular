# ricemath-elliptic-modular

`ELLIPTIC.THETA_Q_MAX()` returns the direct theta-series nome modulus limit.
`ELLIPTIC.REDUCE_MAX_STEPS()` returns the modular reduction iteration limit.
`ELLIPTIC.VERSION()` returns the C library version as text.

Curve functions require exact 64-bit integer inputs that binary64 worksheet
number cells cannot preserve across the full C domain. The XLL has no exact
integer text encoding; exact discriminants and fractions also need 128-bit
results. See [language coverage](../language-coverage.md) for the individual
exclusions and [the XLL README](../../excel-xll/README.md) for available calls.

**Languages:** [Rust](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/perl.md) | [COBOL](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/cobol/README.md) | [Java](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/vb/README.md)

## In plain words

Some curves and swings are not simple circles. This library gives you the numbers for them.

An engineer or a scientist uses it when a plain sine or cosine is not enough. You give the library a number. It gives back the value, or a clear error when the input is not valid. It works with <abbr title="A floating-point number stores an approximate value in 32 binary digits.">`f32`</abbr> and <abbr title="A floating-point number stores an approximate value in 64 binary digits.">`f64`</abbr> numbers, and it needs no extra memory.

**What you can do with it:**
- Find the time of one big pendulum swing with [`ellipk`](#ellipk), a <abbr title="An elliptic integral adds up contributions along a curve, such as an ellipse or a pendulum path.">complete elliptic integral</abbr>.
- Find the length of an arc of an <abbr title="An ellipse is a closed oval obtained by stretching a circle along one direction.">ellipse</abbr> with [`ellipe_incomplete`](#ellipe_incomplete).
- Follow a swing at any moment with the <abbr title="Jacobi functions extend sine and cosine to describe motion such as a large pendulum swing.">Jacobi functions</abbr> in [`jacobi_sn_cn_dn`](#jacobi_sn_cn_dn).
- Turn the shape number <abbr title="A parameter is a number that sets the shape of an ellipse or of a pendulum swing.">`m`</abbr> into the <abbr title="The nome is a number that connects the shape parameter to theta series.">nome</abbr> `q` with [`nome`](#nome-1).
- Sum a <abbr title="A theta function adds a convergent series of terms controlled by the nome.">theta series</abbr> with [`theta3`](#theta3).
- Tell whether two <abbr title="A lattice is a repeating grid of points in the plane.">lattices</abbr> have the same shape with [`klein_j`](#klein_j).
- Draw the <abbr title="A Weierstrass function assigns values to points with two repeating lattice directions.">Weierstrass curve</abbr> of a lattice with [`weierstrass_p`](#weierstrass_p).

**Who uses it:**
- Mechanical engineers find the <abbr title="The period is the time needed for one full repeating motion.">period</abbr> of a large pendulum or a swinging arm.
- Physicists solve motion that a simple sine cannot describe.
- Number theorists test <abbr title="Modular forms are functions with a specified transformation rule under changes of the lattice coordinates.">modular forms</abbr> with [`klein_j`](#klein_j) and [`dedekind_eta`](#dedekind_eta).
- Signal engineers design <abbr title="An elliptic filter separates signal frequencies using Jacobi functions in its design.">elliptic filters</abbr>, which need Jacobi functions.

**Main topics:**
- [Complete elliptic integrals](#complete-elliptic-integrals) ([Wikipedia](https://en.wikipedia.org/wiki/Elliptic_integral)): These give full-range integrals used for ellipse lengths and pendulum periods.
- [Nome](#nome) ([Wikipedia](https://en.wikipedia.org/wiki/Nome_(mathematics))): The number `q` links `m` to theta functions.
- [Real Jacobi functions](#real-jacobi-functions) ([Wikipedia](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions)): These extend sine and cosine to large swings.
- [Complex Jacobi functions](#complex-jacobi-functions) ([Wikipedia](https://en.wikipedia.org/wiki/Complex_number)): These accept a <abbr title="A complex number has a real part and an imaginary part.">complex number</abbr> as input.
- [Theta functions](#theta-functions) ([Wikipedia](https://en.wikipedia.org/wiki/Theta_function)): These sum convergent series that connect the other function groups.
- [Modular functions](#modular-functions) ([Wikipedia](https://en.wikipedia.org/wiki/Modular_form)): These take <abbr title="The lattice parameter tau is a complex number with a positive imaginary part.">`tau`</abbr> and follow known symmetry rules.
- [Modular group](#modular-group) ([Wikipedia](https://en.wikipedia.org/wiki/Modular_group)): This moves `tau` into a <abbr title="A fundamental domain is a standard region containing a representative of each equivalent lattice shape.">fundamental domain</abbr>.
- [Additional functions](#additional-functions) ([Wikipedia](https://en.wikipedia.org/wiki/Weierstrass_elliptic_function)): These include <abbr title="An incomplete integral stops at a supplied angle instead of covering the full standard range.">incomplete integrals</abbr>, <abbr title="Carlson forms express elliptic integrals with arguments that can be exchanged without changing the value.">Carlson forms</abbr> and Weierstrass functions.

**Worked example.** A pendulum has length L = 1 m. Gravity is g = 9.80665 m/s². You release it at 90 degrees. Then `m` = sin²(45 degrees) = 0.5. The period is T = 4 sqrt(L/g) K(m). Here `ellipk(0.5)` returns 1.8540746773013717 (the <abbr title="The arithmetic-geometric mean repeatedly averages two numbers until they agree.">AGM</abbr> gives the same value). So T = 4 × 0.319330 × 1.854075 = 2.3682 s. A small swing would take 2π sqrt(L/g) = 2.0064 s. The large swing is slower.

![Function inputs and groups: m feeds the integrals, Jacobi functions and nome; q feeds theta functions after conversion; tau independently feeds modular functions and reduction.](../images/function-groups.svg)

*Illustration, not to scale.* The drawing shows selected connections. The map below gives the other inputs and call choices.

## Words to know

Each term with a suitable article links to English Wikipedia. Read the article only as a reading aid. The meaning in this library is the one given here.

- **<abbr title="A number that sets the shape of an ellipse or of a pendulum swing.">Parameter `m`</abbr>:** A number that sets the shape of an ellipse or of a pendulum swing. Most functions need `m` from 0 to 1.
- **[Elliptic integral](https://en.wikipedia.org/wiki/Elliptic_integral):** A number that measures the length of an arc of an ellipse.
- **[Jacobi function](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions):** A function like sine or cosine, but for an ellipse. The names are sn, cn and dn.
- **[Amplitude](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions):** The angle, in radians, that goes with a Jacobi function.
- **[Complex number](https://en.wikipedia.org/wiki/Complex_number):** A number with two parts: a real part and an imaginary part.
- **[Nome](https://en.wikipedia.org/wiki/Nome_(mathematics)) `q`:** A small number that goes with `m`. Theta functions take it as input.
- **[Theta function](https://en.wikipedia.org/wiki/Theta_function):** A sum of many terms that repeats in two ways. It is the base of the Jacobi functions.
- **<abbr title="A complex number with an imaginary part above 0 that modular functions take as input.">`tau`</abbr>:** A complex number with an imaginary part above 0. Modular functions take it as input.
- **[Modular function](https://en.wikipedia.org/wiki/Modular_function):** A function of `tau` that stays the same, or changes in a known way, when `tau` moves by a modular step.
- **[Fundamental domain](https://en.wikipedia.org/wiki/Fundamental_domain):** A small region of the upper half plane. Each `tau` has a partner point there.
- **[Dedekind eta](https://en.wikipedia.org/wiki/Dedekind_eta_function):** A function of `tau` that is the base of the discriminant.
- **[Eisenstein series](https://en.wikipedia.org/wiki/Eisenstein_series):** A sum over a lattice (a grid of points). E4 and E6 are the two that this library gives.
- **[Discriminant](https://en.wikipedia.org/wiki/Modular_discriminant):** A number that is zero only when a lattice is not valid. It is not zero in the upper half plane.
- **[Klein j-invariant](https://en.wikipedia.org/wiki/J-invariant):** A number that tells the shape of a lattice. Two lattices of the same shape have the same j.
- **[Radian](https://en.wikipedia.org/wiki/Radian):** A unit of angle. A half turn is pi radians.
- **[AGM](https://en.wikipedia.org/wiki/Arithmetic%E2%80%93geometric_mean):** The arithmetic-geometric mean: a way to find a number by averaging two numbers again and again.
- **[`Result`](https://en.wikipedia.org/wiki/Result_type):** The Rust type that holds a value or an error. Every function here returns it.

- **[Lattice](https://en.wikipedia.org/wiki/Lattice_(group)):** A repeating grid of points. Here `tau` specifies the second direction when the first direction is 1.
- **[Period](https://en.wikipedia.org/wiki/Oscillation):** The time for a pendulum to return to the same position and direction.
- **[Incomplete integral](https://en.wikipedia.org/wiki/Elliptic_integral):** An elliptic integral that ends at an input angle.
- **[Carlson forms](https://en.wikipedia.org/wiki/Carlson_symmetric_form):** Symmetric forms of elliptic integrals, such as `carlson_rf` and `carlson_rd`.
- **[Weierstrass function](https://en.wikipedia.org/wiki/Weierstrass_elliptic_function):** A function that repeats along two independent lattice directions.
- **[Upper half plane](https://en.wikipedia.org/wiki/Upper_half-plane):** The allowed region for `tau`.
- **[Landen transformation](https://en.wikipedia.org/wiki/Landen%27s_transformation):** A step that turns a Jacobi problem into one with a smaller parameter. A chain of steps ends near a plain sine or cosine.
- **[Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method):** A repeated guess that uses the slope of a curve to get closer to a root each time.
- **[Series](https://en.wikipedia.org/wiki/Series_(mathematics)):** A sum of many terms, one after another. The code stops when the next term is too small to matter.
- **[Modular group](https://en.wikipedia.org/wiki/Modular_group):** The set of steps that shift `tau` by a whole number or invert it. Modular functions change in a known way under these steps.
- **[Pole](https://en.wikipedia.org/wiki/Pole_(complex_analysis)):** A point where a function has an infinite value.
- **[Root of unity](https://en.wikipedia.org/wiki/Root_of_unity):** A complex number of size 1 that returns to 1 when raised to a whole-number power.
- **[Derivative](https://en.wikipedia.org/wiki/Derivative):** The rate at which a function changes.

## How the parts fit together

- **Groups.** The library has eight groups: integrals, nome, real and complex Jacobi functions, theta functions, modular functions, the modular group and additional functions.
- **Real path.** Start with `m`. Call [`ellipk`](#ellipk) or [`ellipe`](#ellipe) for the full integral. Supply `u` as well to [`jacobi_sn_cn_dn`](#jacobi_sn_cn_dn) for the three Jacobi values at once. [`jacobi_am`](#jacobi_am) returns the [amplitude](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions) angle in [radians](https://en.wikipedia.org/wiki/Radian).
- **Theta path.** Call [`nome`](#nome-1) to turn `m` into `q`. Use [`parameter_from_nome`](#parameter_from_nome) to go back. Pass `Complex::from_real(q)` and a complex argument `z` to [`theta1`](#theta1) through [`theta4`](#theta4). These four functions require the absolute value of `q` to be at most 0.6. The endpoint `nome(1) = 1` is outside that range.
- **Modular path.** Start with `tau` in the [upper half plane](https://en.wikipedia.org/wiki/Upper_half-plane). Call [`dedekind_eta`](#dedekind_eta), [`eisenstein_e4`](#eisenstein_e4), [`eisenstein_e6`](#eisenstein_e6), [`modular_discriminant`](#modular_discriminant) or [`klein_j`](#klein_j) directly. These functions reduce internally. Call [`reduce_tau`](#reduce_tau) separately when you need its point and transformation data.
- **Output as input.** The real output `q` of `nome` becomes a complex input of the theta functions. After `let reduced = reduce_tau(tau)?`, `reduced.tau` is the reduced point. The other fields describe the transformation. `klein_j(reduced.tau)` gives the same lattice invariant as `klein_j(tau)` within rounding error. Eta, E4, E6 and the discriminant change by their transformation factors, so evaluate them at the original `tau` when you need its values.
- **Alternatives.** Use `jacobi_sn_cn_dn` when you need all three values. Use [`jacobi_sn`](#jacobi_sn), [`jacobi_cn`](#jacobi_cn) or [`jacobi_dn`](#jacobi_dn) when you need one. Use the `_any_m` forms when `m` is outside 0 to 1. Use the `_complex` forms for complex input.
- **Additional paths.** Use [`ellipe_incomplete`](#ellipe_incomplete) for an arc ending at a supplied angle. Use [`carlson_rf`](#carlson_rf) or [`carlson_rd`](#carlson_rd) for symmetric integral inputs. Use [`weierstrass_p`](#weierstrass_p) with `z` and `tau` for a lattice function.

Each function `name` takes `f64`. The form `name_f32` takes `f32` and rounds the result one time. Where `docs/number-forms.tsv` says `native` for `f32`, the function already takes `f32`, as in `ellipk(0.5_f32)`, which gives `Ok(1.8540746)`. The form `name_u` takes measured numbers, a value with its standard deviation. The form `name_ratio` takes integers and exact ratios: a whole number of 32 or 64 bits, or a pair `(numerator, denominator)` of 64-bit integers. For example, `ellipk_ratio((1_i64, 2_i64))` gives `Ok(1.8540746773013717)`, the same as `ellipk(0.5_f64)`.

The ratio input is exact. The result is rounded one time to `f64`, so it is exact only when the true value is itself an `f64` number. A 64-bit integer that `f64` cannot hold, such as 9007199254740993, is an error: `ellipk_ratio(9_007_199_254_740_993_i64)` gives `Err(InvalidInput { .. })`, not a rounded number. The file `docs/number-forms.tsv` lists which forms each function has.

## Uncertain form of each function

A number with an uncertainty is a value and a standard deviation (`std_dev`). The guide [Numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md) shows how to use it. The plain call never changes. Each line below gives the uncertain form, where it gives the warning `near_limit` or a corner, and where an output is unavailable (a jump).

Rules for all functions in scope:

- `near_limit`: the value of an input plus or minus 2 `std_dev` leaves its range. You get the full result and a warning that names the input. It is not a failure.
- A corner is a place where the formula changes and the output steps by at most 0.01 of the `std_dev`. You get the result with the `near_limit` warning and `std_dev` grown by the step.
- A jump is a place where the formula changes and the step is larger. That output is unavailable, with the reason. The other outputs stay normal. A function with one output, or none left, gives an error.
- A `std_dev` that is negative, infinite or NaN gives an error that names `std_dev`.

- `carlson_rc` (in scope): uncertain form `carlson_rc_u`. Warning `near_limit` or corner: x near 0, or y within 2 std_dev of 0. Jump or output unavailable: x = 0 with std_dev above 0.
- `carlson_rd` (in scope): uncertain form `carlson_rd_u`. Warning `near_limit` or corner: same. Jump or output unavailable: x, y or z = 0 with std_dev above 0.
- `carlson_rf` (in scope): uncertain form `carlson_rf_u`. Warning `near_limit` or corner: an argument minus 2 std_dev below 0. Jump or output unavailable: an argument = 0 with std_dev above 0.
- `carlson_rg` (in scope): uncertain form `carlson_rg_u`. Warning `near_limit` or corner: an argument minus 2 std_dev below 0. Jump or output unavailable: an argument = 0 with std_dev above 0.
- `carlson_rj` (in scope): uncertain form `carlson_rj_u`. Warning `near_limit` or corner: an argument minus 2 std_dev below 0. Jump or output unavailable: x, y or z = 0 with std_dev above 0.
- `dedekind_eta` (not in scope): takes plain numbers only, because it takes a Complex number (this library: real inputs only).
- `eisenstein_e2` (not in scope): takes plain numbers only, because it takes a Complex number (this library: real inputs only).
- `eisenstein_e4` (not in scope): takes plain numbers only, because it takes a Complex number (this library: real inputs only).
- `eisenstein_e6` (not in scope): takes plain numbers only, because it takes a Complex number (this library: real inputs only).
- `ellipe` (in scope): uncertain form `ellipe_u`. Warning `near_limit` or corner: m + 2 std_dev above 1. Jump or output unavailable: m = 1 with std_dev above 0.
- `ellipe_incomplete` (in scope): uncertain form `ellipe_incomplete_u`. Warning `near_limit` or corner: m near 1; corner at phi = pi/2 + k pi. Jump or output unavailable: jump at phi, or m = 1.
- `ellipf` (in scope): uncertain form `ellipf_u`. Warning `near_limit` or corner: m near 1; corner at phi = pi/2 + k pi. Jump or output unavailable: jump at phi, or m = 1.
- `ellipk` (in scope): uncertain form `ellipk_u`. Warning `near_limit` or corner: m + 2 std_dev above 1. Jump or output unavailable: m = 1 with std_dev above 0.
- `ellippi` (in scope): uncertain form `ellippi_u`. Warning `near_limit` or corner: n or m near 1. Jump or output unavailable: n = 1 or m = 1 with std_dev above 0.
- `ellippi_incomplete` (in scope): uncertain form `ellippi_incomplete_u`. Warning `near_limit` or corner: n or m near 1; corner at phi. Jump or output unavailable: jump at phi, or n = 1, m = 1.
- `jacobi_am` (in scope): uncertain form `jacobi_am_u`. Warning `near_limit` or corner: m within 2 std_dev of 0 or 1; the m = 1 seam is continuous (corner, no jump). Jump or output unavailable: none.
- `jacobi_arccn` (in scope): uncertain form `jacobi_arccn_u`. Warning `near_limit` or corner: x or m within 2 std_dev of the end of its range (x in [-1, 1], m in [0, 1]). Jump or output unavailable: x at an end of its range with std_dev above 0 (the slope is infinite).
- `jacobi_arcdn` (in scope): uncertain form `jacobi_arcdn_u`. Warning `near_limit` or corner: x or m within 2 std_dev of the end of its range (x in [sqrt(1 - m), 1], m in [0, 1]). Jump or output unavailable: x at an end of its range with std_dev above 0 (the slope is infinite).
- `jacobi_arcsn` (in scope): uncertain form `jacobi_arcsn_u`. Warning `near_limit` or corner: x or m within 2 std_dev of the end of its range (x in [-1, 1], m in [0, 1]). Jump or output unavailable: x at an end of its range with std_dev above 0 (the slope is infinite).
- `jacobi_cn` (in scope): uncertain form `jacobi_cn_u`. Warning `near_limit` or corner: m within 2 std_dev of 0 or 1; the m = 1 seam is continuous (corner, no jump). Jump or output unavailable: none.
- `jacobi_cn_any_m` (in scope): uncertain form `jacobi_cn_any_m_u`. Warning `near_limit` or corner: m within 2 std_dev of 0 or 1; both seams are continuous (corner, step 0, no jump). Jump or output unavailable: none.
- `jacobi_cn_complex` (not in scope): takes plain numbers only, because it takes a Complex number (this library: real inputs only).
- `jacobi_dn` (in scope): uncertain form `jacobi_dn_u`. Warning `near_limit` or corner: m within 2 std_dev of 0 or 1; the m = 1 seam is continuous (corner, no jump). Jump or output unavailable: none.
- `jacobi_dn_any_m` (in scope): uncertain form `jacobi_dn_any_m_u`. Warning `near_limit` or corner: m within 2 std_dev of 0 or 1; both seams are continuous (corner, step 0, no jump). Jump or output unavailable: none.
- `jacobi_dn_complex` (not in scope): takes plain numbers only, because it takes a Complex number (this library: real inputs only).
- `jacobi_epsilon` (in scope): uncertain form `jacobi_epsilon_u`. Warning `near_limit` or corner: m within 2 std_dev of 0 or 1; the m = 1 seam is continuous (corner, no jump). Jump or output unavailable: none.
- `jacobi_sn` (in scope): uncertain form `jacobi_sn_u`. Warning `near_limit` or corner: m within 2 std_dev of 0 or 1; the m = 1 seam is continuous (corner, no jump). Jump or output unavailable: none.
- `jacobi_sn_any_m` (in scope): uncertain form `jacobi_sn_any_m_u`. Warning `near_limit` or corner: m within 2 std_dev of 0 or 1; both seams are continuous (corner, step 0, no jump). Jump or output unavailable: none.
- `jacobi_sn_cn_dn` (in scope): uncertain form `jacobi_sn_cn_dn_u`. Warning `near_limit` or corner: m within 2 std_dev of 0 or 1; the m = 1 seam is continuous (corner, no jump). Jump or output unavailable: none.
- `jacobi_sn_cn_dn_any_m` (in scope): uncertain form `jacobi_sn_cn_dn_any_m_u`. Warning `near_limit` or corner: m within 2 std_dev of 0 or 1; both seams are continuous (corner, step 0, no jump). Jump or output unavailable: none.
- `jacobi_sn_cn_dn_complex` (not in scope): takes plain numbers only, because it takes a Complex number (this library: real inputs only).
- `jacobi_sn_complex` (not in scope): takes plain numbers only, because it takes a Complex number (this library: real inputs only).
- `jacobi_zeta` (in scope): uncertain form `jacobi_zeta_u`. Warning `near_limit` or corner: m within 2 std_dev of 0 or 1; the m = 1 seam is continuous (corner, no jump). Jump or output unavailable: m = 1 with std_dev above 0 (u = 0 is exact).
- `klein_j` (not in scope): takes plain numbers only, because it takes a Complex number (this library: real inputs only).
- `modular_discriminant` (not in scope): takes plain numbers only, because it takes a Complex number (this library: real inputs only).
- `nome` (in scope): uncertain form `nome_u`. Warning `near_limit` or corner: m within 2 std_dev of 0 or 1; corner at m = 1/2 (series and AGM meet, step below 1e-24). Jump or output unavailable: m = 1 with std_dev above 0 (the slope is infinite).
- `parameter_from_nome` (in scope): uncertain form `parameter_from_nome_u`. Warning `near_limit` or corner: q within 2 std_dev of 0 or 1; corner at q = 0.9 (the result is exactly 1 from there, step below 1e-39). Jump or output unavailable: none.
- `reduce_tau` (not in scope): takes plain numbers only, because it takes a Complex number (this library: real inputs only).
- `theta1` (not in scope): takes plain numbers only, because it takes a Complex number (this library: real inputs only).
- `theta1_prime` (not in scope): takes plain numbers only, because it takes a Complex number (this library: real inputs only).
- `theta1_tau` (not in scope): takes plain numbers only, because it takes a Complex number (this library: real inputs only).
- `theta2` (not in scope): takes plain numbers only, because it takes a Complex number (this library: real inputs only).
- `theta2_prime` (not in scope): takes plain numbers only, because it takes a Complex number (this library: real inputs only).
- `theta2_tau` (not in scope): takes plain numbers only, because it takes a Complex number (this library: real inputs only).
- `theta3` (not in scope): takes plain numbers only, because it takes a Complex number (this library: real inputs only).
- `theta3_prime` (not in scope): takes plain numbers only, because it takes a Complex number (this library: real inputs only).
- `theta3_tau` (not in scope): takes plain numbers only, because it takes a Complex number (this library: real inputs only).
- `theta4` (not in scope): takes plain numbers only, because it takes a Complex number (this library: real inputs only).
- `theta4_prime` (not in scope): takes plain numbers only, because it takes a Complex number (this library: real inputs only).
- `theta4_tau` (not in scope): takes plain numbers only, because it takes a Complex number (this library: real inputs only).
- `theta_tau` (not in scope): takes plain numbers only, because it takes a Complex number (this library: real inputs only).
- `weierstrass_g2` (not in scope): takes plain numbers only, because it takes a Complex number (this library: real inputs only).
- `weierstrass_g3` (not in scope): takes plain numbers only, because it takes a Complex number (this library: real inputs only).
- `weierstrass_p` (not in scope): takes plain numbers only, because it takes a Complex number (this library: real inputs only).
- `weierstrass_p_prime` (not in scope): takes plain numbers only, because it takes a Complex number (this library: real inputs only).
- `weierstrass_sigma` (not in scope): takes plain numbers only, because it takes a Complex number (this library: real inputs only).
- `weierstrass_zeta` (not in scope): takes plain numbers only, because it takes a Complex number (this library: real inputs only).

## Complete elliptic integrals

A complete elliptic integral is a number that measures the length of an arc of an ellipse. The two functions here take the parameter `m`.

### ellipk

**In plain words:** Gives the quarter length of the swing path for a pendulum, in a scaled form. You need it when a problem has an ellipse shape or a large swing. The answer is the complete elliptic integral of the first kind, K.

**More detail:** The result is the complete [elliptic integral](https://en.wikipedia.org/wiki/Elliptic_integral) of the first kind, K(m). It grows without limit as `m` goes to 1, so `m` = 1 is an error. The method is the [arithmetic-geometric mean](https://en.wikipedia.org/wiki/Arithmetic%E2%80%93geometric_mean): each step replaces two numbers by their average and their geometric mean, and the two numbers meet quickly. The formula is K = pi / (2 * AGM(1, sqrt(1 - m))).

**How it fits:** Call [`ellipe`](#ellipe) for the second-kind partner. Call [`nome`](#nome-1) when you need `q` for the same `m`. Use [`ellipf`](#ellipf) when the arc ends at an angle.

**Inputs:**
- `m` (the parameter, no unit): a real number. It must be a finite number and not more than 1.

**Result:** A real number greater than 0. It is pi/2 when `m` is 0.

**It fails when:** `m` is not finite or is more than 1. It also fails at `m` = 1, where the value is infinite. It can fail when the iteration does not settle.

**Method:** It uses the arithmetic-geometric mean (AGM): two numbers are averaged again and again until they are equal.

**Sources:** `dlmf` (read directly). Method: `docs/methods/complete.md#ellipk`.

### ellipe

**In plain words:** Gives the arc length of an ellipse, in a scaled form. You need it when you must find how long the curve of an ellipse is. The answer is the complete elliptic integral of the second kind, E.

**More detail:** The result is the complete [elliptic integral](https://en.wikipedia.org/wiki/Elliptic_integral) of the second kind, E(m). It falls from pi/2 at `m` = 0 to 1 at `m` = 1, and it stays finite at both ends. The method is the [arithmetic-geometric mean](https://en.wikipedia.org/wiki/Arithmetic%E2%80%93geometric_mean) with a running sum of the gaps between the two means.

**How it fits:** Pair it with [`ellipk`](#ellipk), which uses the same `m`. Use [`ellipe_incomplete`](#ellipe_incomplete) when the arc ends at an angle.

**Inputs:**
- `m` (the parameter, no unit): a real number. It must be a finite number and not more than 1.

**Result:** A real number. It is pi/2 when `m` is 0 and 1 when `m` is 1.

**It fails when:** `m` is not finite or is more than 1. It can fail when the iteration does not settle.

**Method:** It uses the arithmetic-geometric mean (AGM) with a running sum.

**Sources:** `dlmf` (read directly). Method: `docs/methods/complete.md#ellipe`.

## Nome

The nome is a small number `q` that goes with the parameter `m`. It is the input of the theta functions.

### nome

**In plain words:** Turns the parameter `m` into the nome `q`. You need it when you know `m` and must call a theta function.

**More detail:** The result is the [nome](https://en.wikipedia.org/wiki/Nome_(mathematics)) `q` = exp(-pi * K(1 - m) / K(m)). It rises from 0 at `m` = 0 to 1 at `m` = 1. The code uses a fast [series](https://en.wikipedia.org/wiki/Series_(mathematics)) when `m` is up to one half. Above one half it works with the complementary parameter 1 - `m`.

**How it fits:** Pass the result to [`theta3`](#theta3) and the other theta functions. Use [`parameter_from_nome`](#parameter_from_nome) to go back to `m`. Note that `q` = 1 is outside the range of the theta functions.

**Inputs:**
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A real number `q` from 0 to 1. The ends 0 and 1 give 0 and 1.

**It fails when:** `m` is not a number from 0 to 1.

**Method:** It uses a fast series for `m` up to one half, and the complementary parameter above that.

**Sources:** `dlmf` (read directly). Method: `docs/methods/nome.md#nome`.

### parameter_from_nome

**In plain words:** Turns the nome `q` back into the parameter `m`. You need it when you know `q` and must call a Jacobi function.

**More detail:** The result is the parameter `m` that belongs to a given nome `q`. It undoes [`nome`](#nome-1). The code first finds a start value from a ratio of [theta function](https://en.wikipedia.org/wiki/Theta_function) values. It then refines it with a few steps of [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method), which uses the slope of the curve to improve a guess each time.

**How it fits:** Call it after [`nome`](#nome-1) to test a round trip. Feed its result to [`ellipk`](#ellipk) or [`jacobi_sn_cn_dn`](#jacobi_sn_cn_dn).

**Inputs:**
- `q` (the nome, no unit): a real number from 0 to 1, including both.

**Result:** A real number `m` from 0 to 1.

**It fails when:** `q` is not a number from 0 to 1. It can fail when the iteration does not settle.

**Method:** It uses a ratio of theta series, and then a few Newton steps (a repeated guess that gets better each time).

**Sources:** `dlmf` (read directly). Method: `docs/methods/nome.md#parameter_from_nome`.

## Real Jacobi functions

The Jacobi functions sn, cn and dn are like sine, cosine and a third wave that go with an ellipse. They describe a pendulum that swings far, and other motion that repeats. The amplitude is the angle in radians.

### jacobi_sn_cn_dn

**In plain words:** Gives the three Jacobi values for one input, in one call. You need it when you want more than one of sn, cn and dn, because it costs less than three calls.

**More detail:** The result is sn, cn and dn of the [Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions) at the real argument `u` and parameter `m` from 0 to 1. The three values satisfy sn^2 + cn^2 = 1 and dn^2 = 1 - m * sn^2. The method is the [descending Landen transformation](https://en.wikipedia.org/wiki/Landen%27s_transformation): a chain of steps that replaces `m` by a smaller one each time, until the problem is nearly a plain sine or cosine. The code then climbs back up the chain.

**How it fits:** Use [`jacobi_sn`](#jacobi_sn), [`jacobi_cn`](#jacobi_cn) or [`jacobi_dn`](#jacobi_dn) when you need one value. Use the [`jacobi_sn_cn_dn_any_m`](#jacobi_sn_cn_dn_any_m) form when `m` is outside 0 to 1, and the [`jacobi_sn_cn_dn_complex`](#jacobi_sn_cn_dn_complex) form for a complex argument.

**Inputs:**
- `u` (the argument, no unit): any finite real number.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** Three real numbers: sn, cn and dn.

**It fails when:** `u` is not finite. `m` is not a number from 0 to 1. It can fail when the iteration does not settle.

**Method:** It uses the descending Landen transformation: a chain of steps that makes the problem smaller each time.

**Sources:** `dlmf` (read directly). Method: `docs/methods/jacobi.md#jacobi_sn_cn_dn`.

### jacobi_sn

**In plain words:** Tells you the sine-like Jacobi value. You need it when you track the position of a swinging pendulum.

**More detail:** The result is sn, the sine-like value, of the [Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions) at the real argument `u` and parameter `m` from 0 to 1. It is the sine of the amplitude. The method is the [descending Landen transformation](https://en.wikipedia.org/wiki/Landen%27s_transformation): a chain of steps that replaces `m` by a smaller one each time, until the problem is nearly a plain sine or cosine. The code then climbs back up the chain.

**How it fits:** Use [`jacobi_sn_cn_dn`](#jacobi_sn_cn_dn) when you need all three values. Use the [`jacobi_sn_any_m`](#jacobi_sn_any_m) form when `m` is outside 0 to 1, and the [`jacobi_sn_complex`](#jacobi_sn_complex) form for a complex argument.

**Inputs:**
- `u` (the argument, no unit): any finite real number.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A real number from -1 to 1.

**It fails when:** `u` is not finite. `m` is not a number from 0 to 1.

**Method:** It uses the descending Landen transformation.

**Sources:** `dlmf` (read directly). Method: `docs/methods/jacobi.md#jacobi_sn`.

### jacobi_cn

**In plain words:** Tells you the cosine-like Jacobi value. You need it when you want the other part of the swing, next to sn.

**More detail:** The result is cn, the cosine-like value, of the [Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions) at the real argument `u` and parameter `m` from 0 to 1. It is the cosine of the amplitude. The method is the [descending Landen transformation](https://en.wikipedia.org/wiki/Landen%27s_transformation): a chain of steps that replaces `m` by a smaller one each time, until the problem is nearly a plain sine or cosine. The code then climbs back up the chain.

**How it fits:** Use [`jacobi_sn_cn_dn`](#jacobi_sn_cn_dn) when you need all three values. Use the [`jacobi_cn_any_m`](#jacobi_cn_any_m) form when `m` is outside 0 to 1, and the [`jacobi_cn_complex`](#jacobi_cn_complex) form for a complex argument.

**Inputs:**
- `u` (the argument, no unit): any finite real number.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A real number from -1 to 1.

**It fails when:** `u` is not finite. `m` is not a number from 0 to 1.

**Method:** It uses the descending Landen transformation.

**Sources:** `dlmf` (read directly). Method: `docs/methods/jacobi.md#jacobi_cn`.

### jacobi_dn

**In plain words:** Tells you the third Jacobi value, dn. You need it when a formula asks for the rate of change of the angle.

**More detail:** The result is dn, the value that tells how fast the amplitude grows, of the [Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions) at the real argument `u` and parameter `m` from 0 to 1. It is the square root of 1 - m * sn^2. The method is the [descending Landen transformation](https://en.wikipedia.org/wiki/Landen%27s_transformation): a chain of steps that replaces `m` by a smaller one each time, until the problem is nearly a plain sine or cosine. The code then climbs back up the chain.

**How it fits:** Use [`jacobi_sn_cn_dn`](#jacobi_sn_cn_dn) when you need all three values. Use the [`jacobi_dn_any_m`](#jacobi_dn_any_m) form when `m` is outside 0 to 1, and the [`jacobi_dn_complex`](#jacobi_dn_complex) form for a complex argument.

**Inputs:**
- `u` (the argument, no unit): any finite real number.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A real number. It is never less than the square root of 1 - `m`.

**It fails when:** `u` is not finite. `m` is not a number from 0 to 1.

**Method:** It uses the descending Landen transformation.

**Sources:** `dlmf` (read directly). Method: `docs/methods/jacobi.md#jacobi_dn`.

### jacobi_am

**In plain words:** Tells you the angle of the swing, in radians, that matches the input `u`. You need it when you want an angle and not a position.

**More detail:** The result is the amplitude: the angle whose sine is sn(`u`, `m`). It grows by about pi for each period of `u`, so it is not limited to one turn. The code builds it from the same [descending Landen transformation](https://en.wikipedia.org/wiki/Landen%27s_transformation) steps that give the other [Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions).

**How it fits:** Call [`jacobi_sn_cn_dn`](#jacobi_sn_cn_dn) when you need sn, cn and dn at the same `u`. Call [`jacobi_epsilon`](#jacobi_epsilon) for the integral of dn squared.

**Inputs:**
- `u` (the argument, no unit): any finite real number.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A real number, in radians.

**It fails when:** `u` is not finite. `m` is not a number from 0 to 1.

**Method:** It uses the descending Landen transformation and builds the angle from its steps.

**Sources:** `dlmf` (read directly). Method: `docs/methods/jacobi.md#jacobi_am`.

## Complex Jacobi functions

A complex number has two parts: a real part and an imaginary part. These functions work for an input that is a complex number, written `Complex::new(re, im)`.

### jacobi_sn_cn_dn_complex

**In plain words:** Gives the three Jacobi values for a complex input, in one call. You need it when your input has two parts, for example in a wave problem.

**More detail:** The result is sn, cn and dn of the [Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions) at a complex argument `z`. The code splits `z` into its real and imaginary parts. It evaluates the real functions for each part, then joins them with an addition formula. A [pole](https://en.wikipedia.org/wiki/Pole_(complex_analysis)), where the value is infinite, gives an error.

**How it fits:** Use [`jacobi_sn_cn_dn`](#jacobi_sn_cn_dn) for a real argument. Use [`jacobi_sn_complex`](#jacobi_sn_complex), [`jacobi_cn_complex`](#jacobi_cn_complex) or [`jacobi_dn_complex`](#jacobi_dn_complex) for one value.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** Three complex numbers: sn, cn and dn.

**It fails when:** A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole (a point where the value is infinite). It also fails when the result is not a finite number of the type.

**Method:** It splits the input in two parts and joins the real Jacobi values with an addition formula.

**Sources:** `dlmf` (read directly). Method: `docs/methods/jacobi_complex.md#jacobi_sn_cn_dn_complex`.

### jacobi_sn_complex

**In plain words:** Tells you the sine-like Jacobi value for a complex input. You need it when the input is a complex number and you want only sn.

**More detail:** The result is sn of the [Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions) at a complex argument `z`. The code splits `z` into its real and imaginary parts. It evaluates the real functions for each part, then joins them with an addition formula. A [pole](https://en.wikipedia.org/wiki/Pole_(complex_analysis)), where the value is infinite, gives an error.

**How it fits:** Use [`jacobi_sn`](#jacobi_sn) for a real argument. Use [`jacobi_sn_cn_dn_complex`](#jacobi_sn_cn_dn_complex) for all three values.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A complex number.

**It fails when:** A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole. It also fails when the result is not a finite number of the type.

**Method:** It takes sn from the joined complex values.

**Sources:** `dlmf` (read directly). Method: `docs/methods/jacobi_complex.md#jacobi_sn_complex`.

### jacobi_cn_complex

**In plain words:** Tells you the cosine-like Jacobi value for a complex input. You need it when the input is a complex number and you want only cn.

**More detail:** The result is cn of the [Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions) at a complex argument `z`. The code splits `z` into its real and imaginary parts. It evaluates the real functions for each part, then joins them with an addition formula. A [pole](https://en.wikipedia.org/wiki/Pole_(complex_analysis)), where the value is infinite, gives an error.

**How it fits:** Use [`jacobi_cn`](#jacobi_cn) for a real argument. Use [`jacobi_sn_cn_dn_complex`](#jacobi_sn_cn_dn_complex) for all three values.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A complex number.

**It fails when:** A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole. It also fails when the result is not a finite number of the type.

**Method:** It takes cn from the joined complex values.

**Sources:** `dlmf` (read directly). Method: `docs/methods/jacobi_complex.md#jacobi_cn_complex`.

### jacobi_dn_complex

**In plain words:** Tells you the third Jacobi value for a complex input. You need it when the input is a complex number and you want only dn.

**More detail:** The result is dn of the [Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions) at a complex argument `z`. The code splits `z` into its real and imaginary parts. It evaluates the real functions for each part, then joins them with an addition formula. A [pole](https://en.wikipedia.org/wiki/Pole_(complex_analysis)), where the value is infinite, gives an error.

**How it fits:** Use [`jacobi_dn`](#jacobi_dn) for a real argument. Use [`jacobi_sn_cn_dn_complex`](#jacobi_sn_cn_dn_complex) for all three values.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A complex number.

**It fails when:** A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole. It also fails when the result is not a finite number of the type.

**Method:** It takes dn from the joined complex values.

**Sources:** `dlmf` (read directly). Method: `docs/methods/jacobi_complex.md#jacobi_dn_complex`.

## Theta functions

Theta functions are sums that repeat in two ways. They are the base for the elliptic functions. They take a point `z` and the nome `q`.

### theta1

**In plain words:** Tells you the value of the theta function number 1 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 1.

**More detail:** The result is the [theta function](https://en.wikipedia.org/wiki/Theta_function) of kind 1, which is odd in `z`. It is a [series](https://en.wikipedia.org/wiki/Series_(mathematics)) in the nome `q` and the argument `z`. The code adds terms until the next term is too small to matter. The size of `q` must be at most 0.6, because the series converges slowly near 1.

**How it fits:** Get `q` from [`nome`](#nome-1). Use [`theta1_prime`](#theta1_prime) for the derivative in `z`, or [`theta_tau`](#theta_tau) for all four values from `tau`.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `q` (the nome, no unit): a complex number. Its size must be 0.6 or less (`THETA_Q_MAX`).

**Result:** A complex number.

**It fails when:** `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release).

**Method:** It adds the terms of its series until the next term is too small to matter.

**Sources:** `dlmf` (read directly). Method: `docs/methods/theta.md#theta1`.

### theta2

**In plain words:** Tells you the value of the theta function number 2 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 2.

**More detail:** The result is the [theta function](https://en.wikipedia.org/wiki/Theta_function) of kind 2, which is even in `z`. It is a [series](https://en.wikipedia.org/wiki/Series_(mathematics)) in the nome `q` and the argument `z`. The code adds terms until the next term is too small to matter. The size of `q` must be at most 0.6, because the series converges slowly near 1.

**How it fits:** Get `q` from [`nome`](#nome-1). Use [`theta2_prime`](#theta2_prime) for the derivative in `z`, or [`theta_tau`](#theta_tau) for all four values from `tau`.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `q` (the nome, no unit): a complex number. Its size must be 0.6 or less (`THETA_Q_MAX`).

**Result:** A complex number.

**It fails when:** `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release).

**Method:** It adds the terms of its series until the next term is too small to matter.

**Sources:** `dlmf` (read directly). Method: `docs/methods/theta.md#theta2`.

### theta3

**In plain words:** Tells you the value of the theta function number 3 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 3.

**More detail:** The result is the [theta function](https://en.wikipedia.org/wiki/Theta_function) of kind 3, which is even in `z`. It is a [series](https://en.wikipedia.org/wiki/Series_(mathematics)) in the nome `q` and the argument `z`. The code adds terms until the next term is too small to matter. The size of `q` must be at most 0.6, because the series converges slowly near 1.

**How it fits:** Get `q` from [`nome`](#nome-1). Use [`theta3_prime`](#theta3_prime) for the derivative in `z`, or [`theta_tau`](#theta_tau) for all four values from `tau`.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `q` (the nome, no unit): a complex number. Its size must be 0.6 or less (`THETA_Q_MAX`).

**Result:** A complex number.

**It fails when:** `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release).

**Method:** It adds the terms of its series until the next term is too small to matter.

**Sources:** `dlmf` (read directly). Method: `docs/methods/theta.md#theta3`.

### theta4

**In plain words:** Tells you the value of the theta function number 4 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 4.

**More detail:** The result is the [theta function](https://en.wikipedia.org/wiki/Theta_function) of kind 4, which is even in `z`, with alternating signs in its terms. It is a [series](https://en.wikipedia.org/wiki/Series_(mathematics)) in the nome `q` and the argument `z`. The code adds terms until the next term is too small to matter. The size of `q` must be at most 0.6, because the series converges slowly near 1.

**How it fits:** Get `q` from [`nome`](#nome-1). Use [`theta4_prime`](#theta4_prime) for the derivative in `z`, or [`theta_tau`](#theta_tau) for all four values from `tau`.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `q` (the nome, no unit): a complex number. Its size must be 0.6 or less (`THETA_Q_MAX`).

**Result:** A complex number.

**It fails when:** `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release).

**Method:** It adds the terms of its series until the next term is too small to matter.

**Sources:** `dlmf` (read directly). Method: `docs/methods/theta.md#theta4`.

## Modular functions

A modular function takes a point `tau` in the upper half of the complex plane. Its value stays the same, or changes in a known way, when `tau` moves by a modular step.

### dedekind_eta

**In plain words:** Tells you the Dedekind eta value at `tau`. You need it when a number problem or a string model asks for eta.

**More detail:** The result is the [Dedekind eta function](https://en.wikipedia.org/wiki/Dedekind_eta_function) of `tau`, a product that is the base of the discriminant. The code moves `tau` into the [fundamental domain](https://en.wikipedia.org/wiki/Fundamental_domain) with steps of the [modular group](https://en.wikipedia.org/wiki/Modular_group). It sums the product there and puts back the root of unity (a complex number of size 1) that the steps changed.

**How it fits:** It is the base of [`modular_discriminant`](#modular_discriminant). Use [`reduce_tau`](#reduce_tau) to see the steps that the code takes.

**Inputs:**
- `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.

**Result:** A complex number.

**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.

**Method:** It moves `tau` to the fundamental domain, sums a product, and puts back the root of unity.

**Sources:** `dlmf` (read directly). Method: `docs/methods/eta.md#dedekind_eta`.

### eisenstein_e4

**In plain words:** Tells you the Eisenstein series E4 at `tau`. You need it when you build the j-invariant or the shape of a lattice.

**More detail:** The result is the [Eisenstein series](https://en.wikipedia.org/wiki/Eisenstein_series) E4: a sum over a lattice of points. The code moves `tau` into the [fundamental domain](https://en.wikipedia.org/wiki/Fundamental_domain). It then sums the q-series, a [series](https://en.wikipedia.org/wiki/Series_(mathematics)) in the nome of the reduced point. The code puts back the factor of the move, so the result is the value at the original `tau`.

**How it fits:** Use it with [`eisenstein_e6`](#eisenstein_e6) to build [`klein_j`](#klein_j) or [`weierstrass_g2`](#weierstrass_g2).

**Inputs:**
- `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.

**Result:** A complex number.

**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.

**Method:** It moves `tau` to the fundamental domain and sums the q-series.

**Sources:** `dlmf` (not read yet). Method: `docs/methods/modular.md#eisenstein_e4`.

### eisenstein_e6

**In plain words:** Tells you the Eisenstein series E6 at `tau`. You need it next to E4 for the shape of a lattice.

**More detail:** The result is the [Eisenstein series](https://en.wikipedia.org/wiki/Eisenstein_series) E6: a sum over a lattice of points. The code moves `tau` into the [fundamental domain](https://en.wikipedia.org/wiki/Fundamental_domain). It then sums the q-series, a [series](https://en.wikipedia.org/wiki/Series_(mathematics)) in the nome of the reduced point. The code puts back the factor of the move, so the result is the value at the original `tau`.

**How it fits:** Use it with [`eisenstein_e4`](#eisenstein_e4) to build [`klein_j`](#klein_j) or [`weierstrass_g3`](#weierstrass_g3).

**Inputs:**
- `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.

**Result:** A complex number.

**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.

**Method:** It moves `tau` to the fundamental domain and sums the q-series.

**Sources:** `dlmf` (not read yet). Method: `docs/methods/modular.md#eisenstein_e6`.

### modular_discriminant

**In plain words:** Tells you the modular discriminant at `tau`. It is zero nowhere in the upper half plane, so you can divide by it.

**More detail:** The result is the [modular discriminant](https://en.wikipedia.org/wiki/Modular_discriminant), a number that is never zero in the upper half plane. The code moves `tau` into the [fundamental domain](https://en.wikipedia.org/wiki/Fundamental_domain) and uses the q-product, which is a product of terms in the nome. It equals eta to the 24th power.

**How it fits:** It comes from [`dedekind_eta`](#dedekind_eta). It is the denominator in [`klein_j`](#klein_j).

**Inputs:**
- `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.

**Result:** A complex number.

**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.

**Method:** It moves `tau` to the fundamental domain and uses the q-product.

**Sources:** `dlmf` (not read yet). Method: `docs/methods/modular.md#modular_discriminant`.

### klein_j

**In plain words:** Tells you the Klein j-invariant at `tau`. You need it to know if two lattices have the same shape: equal shapes give equal j.

**More detail:** The result is the [Klein j-invariant](https://en.wikipedia.org/wiki/J-invariant): a number that is the same for two lattices of the same shape. The code takes the ratio of E4 cubed to the discriminant, in a scaled form. At `tau` = i the value is 1728.

**How it fits:** It joins [`eisenstein_e4`](#eisenstein_e4) and [`modular_discriminant`](#modular_discriminant). Use [`reduce_tau`](#reduce_tau) to move `tau` first when you need the reduced point.

**Inputs:**
- `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.

**Result:** A complex number. It is 1728 at `tau` = i.

**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.

**Method:** It joins E4 and the discriminant in the ratio E4 cubed over the discriminant.

**Sources:** `dlmf` (read directly). Method: `docs/methods/modular.md#klein_j`.

## Modular group

The modular group is the set of steps that move `tau` by a whole-number shift or an inversion. Each step has a matrix of four whole numbers.

### reduce_tau

**In plain words:** Moves `tau` to the point of the same family that is easiest to use. You need it when you want the small, standard point for `tau` and the matrix that gets there.

**More detail:** The result is a point of the [fundamental domain](https://en.wikipedia.org/wiki/Fundamental_domain) that matches `tau` under the [modular group](https://en.wikipedia.org/wiki/Modular_group). It also holds the matrix of whole numbers `a`, `b`, `c` and `d` that did the move, and `eta_root`. The method shifts `tau` by whole numbers and inverts it, one step at a time, until the point is inside the domain. The whole numbers are exact, so a point very far from the origin is an error.

**How it fits:** The modular functions such as [`dedekind_eta`](#dedekind_eta) and [`klein_j`](#klein_j) call it for you. Use [`Reduced::automorphy_factor`](#reducedautomorphy_factor) to get the factor `c * tau + d` from the result.

**Inputs:**
- `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.

**Result:** A `Reduced` value. It holds the new `tau`, the whole numbers `a`, `b`, `c` and `d` of the matrix, and `eta_root`, a whole number from 0 to 23.

**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type,. It also fails when the result is not a finite number of the type.

**Method:** It shifts and inverts `tau` step by step until it lies in the fundamental domain.

**Sources:** `dlmf` (read directly). Method: `docs/methods/modular_group.md#reduce_tau`.

### Reduced::automorphy_factor

**Excel Office.js:** The WebAssembly wrapper reserves `automorphyFactor`, accepts no reduced-record argument and returns `BAD_CALL` (100). See the [Excel coverage limits](../../excel/README.md#c-api-coverage-limits). The XLL also does not offer this function because its cell interface does not accept a `Reduced` record. The Excel page gives the substitute.

**In plain words:** Gives the number `c * tau + d` for the matrix of a reduction. You need it when you must undo or check a reduction by hand.

**More detail:** The result is the complex number `c * tau + d` that goes with the matrix of a reduction. It is the factor by which modular functions change under the [modular group](https://en.wikipedia.org/wiki/Modular_group). The code rounds the real part once, so the result is as close to exact as the number type allows.

**How it fits:** Call [`reduce_tau`](#reduce_tau) first: this method belongs to its result. Use the factor to relate [`eisenstein_e4`](#eisenstein_e4) at the reduced point to the value at `tau`.

**Inputs:**
- `tau` (a complex number, no unit): the original point that you gave to `reduce_tau`. Both parts must be finite.

**Result:** A complex number.

**It fails when:** It does not return an error.

**Method:** It computes `c * tau + d` with one rounding in the real part.

## Uncertain forms (Rust)

The `Measured` type is shared by the ricemath libraries: it comes from the crate `ricemath-core` (`ricemath_core::measured`), so a measured value of this library goes into another ricemath library with no conversion.

Each function below has a plain call, shown first in its own section, and an uncertain call. The uncertain call takes one `Measured` argument (value and standard deviation) for each real input and gives the same value with a standard deviation. The `_propagate` form takes arrays and an optional correlation matrix and gives the gradient too.

| Plain call | Uncertain call | Warning `near_limit` | Output unavailable |
|---|---|---|---|
| `ellipk(m)` | `ellipk_u(Measured m)` | m + 2 std_dev above 1 | m = 1 with std_dev above 0 |
| `ellipe(m)` | `ellipe_u(Measured m)` | m + 2 std_dev above 1 | m = 1 with std_dev above 0 |
| `ellipf(phi, m)` | `ellipf_u(Measured phi, Measured m)` | m near 1; corner at phi = pi/2 + k pi | jump at phi, or m = 1 |
| `ellipe_incomplete(phi, m)` | `ellipe_incomplete_u(Measured phi, Measured m)` | m near 1; corner at phi = pi/2 + k pi | jump at phi, or m = 1 |
| `ellippi(n, m)` | `ellippi_u(Measured n, Measured m)` | n or m near 1 | n = 1 or m = 1 with std_dev above 0 |
| `ellippi_incomplete(n, phi, m)` | `ellippi_incomplete_u(Measured n, Measured phi, Measured m)` | n or m near 1; corner at phi | jump at phi, or n = 1, m = 1 |
| `carlson_rf(x, y, z)` | `carlson_rf_u(Measured x, y, z)` | an argument minus 2 std_dev below 0 | an argument = 0 with std_dev above 0 |
| `carlson_rd(x, y, z)` | `carlson_rd_u(Measured x, y, z)` | same | x, y or z = 0 with std_dev above 0 |
| `carlson_rc(x, y)` | `carlson_rc_u(Measured x, y)` | x near 0, or y within 2 std_dev of 0 | x = 0 with std_dev above 0 |
| `carlson_rj(x, y, z, p)` | `carlson_rj_u(Measured x, y, z, p)` | an argument minus 2 std_dev below 0 | x, y or z = 0 with std_dev above 0 |
| `carlson_rg(x, y, z)` | `carlson_rg_u(Measured x, y, z)` | an argument minus 2 std_dev below 0 | an argument = 0 with std_dev above 0 |
| `jacobi_sn_cn_dn(u, m)` | `jacobi_sn_cn_dn_u(Measured u, Measured m)` (sn, cn, dn each a result) | m within 2 std_dev of 0 or 1; the m = 1 seam is continuous (corner, no jump) | none |
| `jacobi_sn(u, m)` | `jacobi_sn_u(Measured u, Measured m)` | m within 2 std_dev of 0 or 1; the m = 1 seam is continuous (corner, no jump) | none |
| `jacobi_cn(u, m)` | `jacobi_cn_u(Measured u, Measured m)` | m within 2 std_dev of 0 or 1; the m = 1 seam is continuous (corner, no jump) | none |
| `jacobi_dn(u, m)` | `jacobi_dn_u(Measured u, Measured m)` | m within 2 std_dev of 0 or 1; the m = 1 seam is continuous (corner, no jump) | none |
| `jacobi_am(u, m)` | `jacobi_am_u(Measured u, Measured m)` | m within 2 std_dev of 0 or 1; the m = 1 seam is continuous (corner, no jump) | none |
| `jacobi_epsilon(u, m)` | `jacobi_epsilon_u(Measured u, Measured m)` | m within 2 std_dev of 0 or 1; the m = 1 seam is continuous (corner, no jump) | none |
| `jacobi_zeta(u, m)` | `jacobi_zeta_u(Measured u, Measured m)` | m within 2 std_dev of 0 or 1; the m = 1 seam is continuous (corner, no jump) | m = 1 with std_dev above 0 (u = 0 is exact) |
| `jacobi_sn_cn_dn_any_m(u, m)` | `jacobi_sn_cn_dn_any_m_u(Measured u, Measured m)` (sn, cn, dn each a result) | m within 2 std_dev of 0 or 1; both seams are continuous (corner, step 0, no jump) | none |
| `jacobi_sn_any_m(u, m)` | `jacobi_sn_any_m_u(Measured u, Measured m)` | m within 2 std_dev of 0 or 1; both seams are continuous (corner, step 0, no jump) | none |
| `jacobi_cn_any_m(u, m)` | `jacobi_cn_any_m_u(Measured u, Measured m)` | m within 2 std_dev of 0 or 1; both seams are continuous (corner, step 0, no jump) | none |
| `jacobi_dn_any_m(u, m)` | `jacobi_dn_any_m_u(Measured u, Measured m)` | m within 2 std_dev of 0 or 1; both seams are continuous (corner, step 0, no jump) | none |
| `jacobi_arcsn(x, m)` | `jacobi_arcsn_u(Measured x, Measured m)` | x or m within 2 std_dev of the end of its range (x in [-1, 1], m in [0, 1]) | x at an end of its range with std_dev above 0 (the slope is infinite) |
| `jacobi_arccn(x, m)` | `jacobi_arccn_u(Measured x, Measured m)` | x or m within 2 std_dev of the end of its range (x in [-1, 1], m in [0, 1]) | x at an end of its range with std_dev above 0 (the slope is infinite) |
| `jacobi_arcdn(x, m)` | `jacobi_arcdn_u(Measured x, Measured m)` | x or m within 2 std_dev of the end of its range (x in [sqrt(1 - m), 1], m in [0, 1]) | x at an end of its range with std_dev above 0 (the slope is infinite) |
| `nome(m)` | `nome_u(Measured m)` | m within 2 std_dev of 0 or 1; corner at m = 1/2 (series and AGM meet, step below 1e-24) | m = 1 with std_dev above 0 (the slope is infinite) |
| `parameter_from_nome(q)` | `parameter_from_nome_u(Measured q)` | q within 2 std_dev of 0 or 1; corner at q = 0.9 (the result is exactly 1 from there, step below 1e-39) | none |

Side by side for `carlson_rf`:

```rust
use ricemath_elliptic_modular::complete::{carlson_rf, carlson_rf_u};
use ricemath_elliptic_modular::uncertain::Measured;
let plain = carlson_rf(1.0_f64, 2.0, 3.0).unwrap();
let u = carlson_rf_u(
    Measured::new(1.0_f64, 0.01).unwrap(),
    Measured::new(2.0_f64, 0.01).unwrap(),
    Measured::new(3.0_f64, 0.01).unwrap(),
).unwrap();
assert_eq!(u.value, plain);
```

The Carlson functions have no seam where the value jumps. Where a slope is infinite (an argument 0) the output is unavailable only if that input has a standard deviation above 0; `_propagate` gives it as unavailable also for an exact input.

## Curves over a prime field

This part computes with the curves y^2 = x^3 + A x + B. It gives the exact discriminant and j-invariant, adds points on the curve modulo a prime, counts the points, and turns the counts into the numbers a_p, the angles and the L-series sums. Teachers and people who plot Sato-Tate histograms use it. It lives in the module `curve` and uses whole numbers, not the real-number types of the other parts.

**Languages:** The functions of this part are in Rust, Go (package `ellipticmodular`, see `docs/go.md`), Ada (`Ricemath_Elliptic_Modular.Curve`, see `docs/ada.md`), WebAssembly and JavaScript (the members `curveDiscriminant`, `curvePointCount`, `frobeniusTrace`, `lSeries` and others, with `BigInt` for 64-bit whole numbers; see `docs/wasm.md` and `wasm/js/README.md`) and Excel (`ELLIPTIC.CURVE_DISCRIMINANT`, `ELLIPTIC.CURVE_POINT_COUNT`, `ELLIPTIC.FROBENIUS_TRACE`, `ELLIPTIC.L_SERIES` and others, with text for numbers of more than 15 digits; see `docs/excel.md`). The Excel function `ELLIPTIC.L_SERIES` gives the sum and `ELLIPTIC.L_SERIES_TAIL_BOUND` gives the bound of its rest, because one cell cannot hold an infinite bound. The page of each language has the call and an example.

Go names the exact operations `Curve.Discriminant`, `Curve.JInvariant` and
`Curve.JInvariantFraction`. Its field operations are `CurveFp.IsOnCurve`, `CurveFp.Add`,
`CurveFp.Double`, `CurveFp.Neg` and `CurveFp.ScalarMul`. Counting uses `CurveFp.PointCount`,
`CurveFp.PointCountBSGS`, `CurveFp.PointCountLegendre` and the package function
`PointCountWorkLen`; the primality test is `IsPrime`.
See the [Go curve API table](../../go/README.md#curves) for the C-to-Go name mapping and input requirements.

### Curve::new

**In plain words:** Makes the curve y^2 = x^3 + A x + B over the rational numbers and gives its exact discriminant and j-invariant. You need it to find the primes where the curve is bad. A curve with a zero discriminant is an error.

**More detail:** The discriminant is -16 (4 A^3 + 27 B^2), computed exactly in 128-bit whole numbers. The j-invariant is 1728 * 4 A^3 / (4 A^3 + 27 B^2) as a reduced fraction, and also as a `f64`. A product that is too large gives an error and not a wrong number.

**How it fits:** Use [`CurveFp::new`](#curvefpnew) for the same curve modulo a prime. Use [`l_coefficients`](#l_coefficients) when you have the traces.

**Inputs:**
- `a`, `b` (no unit): whole numbers of type `i64`. The discriminant must not be 0.

**Result:** A `Curve` with `discriminant()`, `j_invariant_fraction()` and `j_invariant()`.

**It fails when:** the discriminant is 0, or a product does not fit in 128 bits (about `|a|` above 2^40 or `|b|` above 2^58).

**Method:** Checked whole-number arithmetic, then a greatest common divisor for the fraction.

Example: `Curve::new(-16, 16)` has discriminant 151552 and j = 110592/37.

### CurveFp::new

**In plain words:** Makes the same curve modulo a prime p, so that you can add points. You need it before you count points or test the order of a point. The prime must be at least 5 and below 2^62.

**More detail:** The test of p is exact (Miller and Rabin with fixed bases). The methods `is_on_curve`, `neg`, `add`, `double` and `scalar_mul` are the group law, with products in 128 bits. A prime where the curve is singular is an error: give a_p there yourself.

**How it fits:** Call [`CurveFp::point_count`](#curvefppoint_count) for the number of points. Call [`Curve::new`](#curvenew) for the exact side.

**Inputs:**
- `a`, `b` (no unit): whole numbers, reduced modulo p.
- `p` (no unit): a prime with 5 <= p < 2^62.

**Result:** A `CurveFp`. A point is `Point::Infinity` or `Point::Affine { x, y }`.

**It fails when:** p is out of range or not prime, or 4 a^3 + 27 b^2 is 0 modulo p.

**Method:** Chord and tangent formulas with the inverse by Fermat's little theorem.

Example: `CurveFp::new(1, 1, 7)` accepts the point (0, 1).

### CurveFp::point_count

**In plain words:** Counts the points of the curve modulo p, with the point at infinity. You need it to get the trace a_p. For p up to 4096 it adds Legendre symbols; above that it uses baby steps and giant steps.

**More detail:** The count is p + 1 + the sum over x of the Legendre symbol of x^3 + A x + B. For large p the code looks for the order of random points (from a fixed seed) in the interval p + 1 - 2 sqrt p to p + 1 + 2 sqrt p. When more than one value is left it tests more points and the quadratic twist. The same call always gives the same count.

**How it fits:** Pass the count to [`frobenius_trace`](#frobenius_trace). Use `point_count_work_len(p)` for the length of the memory that you give.

**Inputs:**
- `work` (`u64` values): memory of at least `point_count_work_len(p)` values, about 1.4 p^(1/4). It is not used for p up to 4096.

**Result:** The number of points, a whole number.

**It fails when:** `work` is too short, or 200 points do not decide the count.

**Method:** Legendre sum, or baby steps and giant steps; the largest prime tested is in `docs/expansion/curves-over-prime-fields.md`.

Example: `CurveFp::new(-16, 16, 5)` has 8 points.

### CurveFp::add

**In plain words:** Adds two points of the curve modulo p. You need it to follow the group of points. The point at infinity is the zero.

**More detail:** The points must lie on the curve; the code does not check this. `double`, `neg` and `scalar_mul` use the same formulas. A multiple k times a point is the point at infinity when k is a multiple of the order of the point.

**How it fits:** Use [`CurveFp::new`](#curvefpnew) to make the curve first. Use [`CurveFp::point_count`](#curvefppoint_count) for the size of the group.

**Inputs:**
- `p1`, `p2` (points): points on the curve.

**Result:** A point on the curve.

**It fails when:** it does not fail; a point that is not on the curve gives a meaningless point.

**Method:** The chord and tangent rule.

### frobenius_trace

**In plain words:** Gives the trace a_p = p + 1 - count. You need it as the input of the angle, the Euler factor and the L-series. The trace is always between -2 sqrt p and 2 sqrt p.

**More detail:** This is Hasse's bound, and the function checks it. A count outside the bound is an error, since it means a wrong count. The trace is a whole number.

**How it fits:** Take the count from [`CurveFp::point_count`](#curvefppoint_count). Pass the trace to [`sato_tate_angle`](#sato_tate_angle).

**Inputs:**
- `p` (no unit): a prime, 2 <= p < 2^62.
- `count` (no unit): the number of points with infinity.

**Result:** The trace as an `i64`.

**It fails when:** p is out of range or the trace is outside the Hasse bound.

**Method:** One subtraction in 128-bit numbers and a bound check.

**Sources:** definition in the method page. Method: `docs/methods/curve.md#frobenius_trace`.

### sato_tate_angle

**In plain words:** Gives the angle theta with cos(theta) = a_p / (2 sqrt p), in radians. You need it for a Sato-Tate histogram. The angle is between 0 and pi.

**More detail:** For many primes the angles of a curve without complex multiplication follow the density 2/pi sin^2(theta). The function checks the Hasse bound before it takes the arc cosine.

**How it fits:** Take the trace from [`frobenius_trace`](#frobenius_trace). Use [`euler_factor`](#euler_factor) for the local factor of the same prime.

**Inputs:**
- `a_p` (no unit): the trace.
- `p` (no unit): the prime.

**Result:** A real number in radians, from 0 to pi.

**It fails when:** p is below 2, or a_p is outside the Hasse bound.

**Method:** Arc cosine through `libm`.

**Sources:** definition in the method page. Method: `docs/methods/curve.md#sato_tate_angle`.

### euler_factor

**In plain words:** Gives the local factor 1 / (1 - a_p p^-s + p^(1-2s)) of the L-series at one prime. You need it to build an Euler product. At a bad prime the last term is left out.

**More detail:** The number s is real. The factor is the inverse of a quadratic in p^-s, so it is large where the quadratic is near zero. A zero denominator is an error.

**How it fits:** Multiply the factors for many primes and compare with [`l_series`](#l_series). Take a_p from [`frobenius_trace`](#frobenius_trace).

**Inputs:**
- `a_p`, `p` (no unit): the trace and the prime.
- `good` (flag): false at a bad prime.
- `s` (no unit): a finite real number.

**Result:** A real number.

**It fails when:** p is below 2, s is not finite, a_p breaks the Hasse bound at a good prime, or the denominator is 0.

**Method:** Exponentials and logarithms through `libm`.

**Sources:** definition in the method page. Method: `docs/methods/curve.md#euler_factor`.

### l_coefficients

**In plain words:** Builds the coefficients a_1 to a_M of the L-series from the traces that you give. You need them for a sum of the series. At a bad prime the second part of the rule is left out.

**More detail:** The rules are a(p^(k+1)) = a_p a(p^k) - p a(p^(k-1)) and a(m n) = a(m) a(n) for coprime m and n. The traces at p = 2, p = 3 and at primes that are bad for the short model only cannot come from the short model, so you give them.

**How it fits:** Pass the result to [`l_series`](#l_series) or [`l_value_at_1`](#l_value_at_1).

**Inputs:**
- `ap` (whole numbers): index i holds the trace at the prime i + 1.
- `bad` (flags): index i is true at a bad prime.
- `out` (whole numbers): the result slice; its length is M.

**Result:** `out` holds a_1 to a_M.

**It fails when:** `ap` or `bad` is shorter than `out`, a trace breaks its bound, or a value does not fit in `i64`.

**Method:** The smallest prime factor of each n, and the two rules above.

### l_series

**In plain words:** Sums the first M terms of the L-series at a real number s above 3/2. You need it to check an Euler product. It also gives a bound of the terms that are left out.

**More detail:** The bound uses the divisor bound d(n) <= 1.54 n^(1/3), which was found by a computer search and not proved. It is finite only for s above 11/6; for s between 3/2 and 11/6 the bound is infinite.

**How it fits:** Take the coefficients from [`l_coefficients`](#l_coefficients). For s = 1 use [`l_value_at_1`](#l_value_at_1).

**Inputs:**
- `coeffs` (whole numbers): a_1 to a_M.
- `s` (no unit): a real number above 3/2.

**Result:** `LValue { value, tail_bound }`.

**It fails when:** `coeffs` is empty or s is not above 3/2.

**Method:** A direct sum with `libm`.

### l_value_at_1

**In plain words:** Gives L(E, 1) from the coefficients, the conductor N and the root number w. You need it to test the Birch and Swinnerton-Dyer values. If w is -1 the value is 0.

**More detail:** The sum is (1 + w) times the sum of a_n / n exp(-2 pi n / sqrt N). The terms fall like an exponential, so a few dozen terms are enough for small N. The bound of the rest uses |a_n / n| <= 2.

**How it fits:** Take the coefficients from [`l_coefficients`](#l_coefficients). For other s use [`l_series`](#l_series).

**Inputs:**
- `coeffs` (whole numbers): a_1 to a_M.
- `conductor` (no unit): N, from 1 to 2^53.
- `root_number` (no unit): 1 or -1.

**Result:** `LValue { value, tail_bound }`.

**It fails when:** `coeffs` is empty, N is out of range, or w is not 1 or -1.

**Method:** A direct sum with `libm`.

Example: for the curve 11a1 with N = 11 and w = 1 the value is 0.2538418608559107.

#### When not to use this

Do not use this code for cryptography: it is not constant time. It does not work with number fields, ranks or proofs; use PARI/GP or SageMath for those. It does not count points for primes above 2^62.

## Additional functions

### carlson_rf

**In plain words:** Gives the Carlson first-kind RF integral. You can use it to build elliptic integrals from a common set of functions.

**More detail:** The result is the symmetric form of the first kind, RF(x, y, z). The [Carlson symmetric forms](https://en.wikipedia.org/wiki/Carlson_symmetric_form) are integrals that treat their arguments alike, so many other [elliptic integral](https://en.wikipedia.org/wiki/Elliptic_integral)s can be written with them. Duplication repeats a step that shrinks the spread of the arguments, and a short series finishes the job when they are nearly equal. The arguments must be finite and at least 0.

**How it fits:** Use [`ellipf`](#ellipf) for the angle form, or [`carlson_rd`](#carlson_rd) for the second-kind partner.

**Inputs:**
- `x` (double, none): Finite and at least 0; at most one of x, y and z may be 0.
- `y` (double, none): Finite and at least 0.
- `z` (double, none): Finite and at least 0.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It uses Carlson duplication and a series near equal arguments.

**Sources:** `dlmf` (read directly); `carlson1995` (not read yet). Method: `docs/methods/complete.md#carlson_rf`.

### carlson_rd

**In plain words:** Gives the Carlson second-kind RD integral. You can use it to build elliptic integrals from a common set of functions.

**More detail:** The result is the symmetric form of the second kind, RD(x, y, z). The [Carlson symmetric forms](https://en.wikipedia.org/wiki/Carlson_symmetric_form) are integrals that treat their arguments alike, so many other [elliptic integral](https://en.wikipedia.org/wiki/Elliptic_integral)s can be written with them. Duplication repeats a step that shrinks the spread of the arguments, and a short series finishes the job when they are nearly equal. The arguments must be finite and at least 0.

**How it fits:** Use [`carlson_rf`](#carlson_rf) for the first-kind partner. Use [`ellipe_incomplete`](#ellipe_incomplete) for an arc ending at an angle.

**Inputs:**
- `x` (double, none): Finite and at least 0.
- `y` (double, none): Finite and at least 0.
- `z` (double, none): Finite and above 0; x and y cannot both be 0.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It uses Carlson duplication and a series near equal arguments.

**Sources:** `dlmf` (read directly); `carlson1995` (not read yet). Method: `docs/methods/complete.md#carlson_rd`.

### carlson_rc

**In plain words:** Gives the Carlson degenerate RC integral. You can use it to build elliptic integrals from a common set of functions.

**More detail:** The result is the degenerate form RC(x, y), where two arguments are equal. The [Carlson symmetric forms](https://en.wikipedia.org/wiki/Carlson_symmetric_form) are integrals that treat their arguments alike, so many other [elliptic integral](https://en.wikipedia.org/wiki/Elliptic_integral)s can be written with them. Duplication repeats a step that shrinks the spread of the arguments, and a short series finishes the job when they are nearly equal. The arguments must be finite and at least 0.

**How it fits:** It is a special case of [`carlson_rf`](#carlson_rf). Use [`carlson_rj`](#carlson_rj) when you need the third-kind form.

**Inputs:**
- `x` (double, none): Finite and at least 0.
- `y` (double, none): Finite and not 0; negative y selects the Cauchy principal value.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It uses Carlson duplication and a series near equal arguments.

**Sources:** `dlmf` (read directly); `carlson1995` (not read yet). Method: `docs/methods/complete.md#carlson_rc`.

### carlson_rj

**In plain words:** Gives the Carlson third-kind RJ integral. You can use it to build elliptic integrals from a common set of functions.

**More detail:** The result is the symmetric form of the third kind, RJ(x, y, z, p). The [Carlson symmetric forms](https://en.wikipedia.org/wiki/Carlson_symmetric_form) are integrals that treat their arguments alike, so many other [elliptic integral](https://en.wikipedia.org/wiki/Elliptic_integral)s can be written with them. Duplication repeats a step that shrinks the spread of the arguments, and a short series finishes the job when they are nearly equal. The arguments must be finite and at least 0.

**How it fits:** Use [`carlson_rc`](#carlson_rc) for the degenerate case. Use [`ellippi`](#ellippi) for the angle form.

**Inputs:**
- `x` (double, none): Finite and at least 0; at most one of x, y and z may be 0.
- `y` (double, none): Finite and at least 0.
- `z` (double, none): Finite and at least 0.
- `p` (double, none): Finite and above 0.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It uses Carlson duplication and a series near equal arguments.

**Sources:** `dlmf` (read directly); `carlson1995` (not read yet). Method: `docs/methods/complete.md#carlson_rj`.

### carlson_rg

**In plain words:** Gives the Carlson second-kind RG integral. You can use it to build elliptic integrals from a common set of functions.

**More detail:** The result is the symmetric form RG(x, y, z), which gives the second-kind integral. The [Carlson symmetric forms](https://en.wikipedia.org/wiki/Carlson_symmetric_form) are integrals that treat their arguments alike, so many other [elliptic integral](https://en.wikipedia.org/wiki/Elliptic_integral)s can be written with them. It uses RF and RD in one formula and has separate formulas for arguments equal to 0. The arguments must be finite and at least 0.

**How it fits:** It builds on [`carlson_rf`](#carlson_rf) and [`carlson_rd`](#carlson_rd).

**Inputs:**
- `x` (double, none): Finite and at least 0.
- `y` (double, none): Finite and at least 0.
- `z` (double, none): Finite and at least 0.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It combines RF and RD, with separate formulas at zero arguments.

**Sources:** `dlmf` (read directly); `carlson1995` (not read yet). Method: `docs/methods/complete.md#carlson_rg`.

### ellipf

**In plain words:** Gives the first-kind elliptic integral up to the angle `phi`. You can use it when you need only part of the complete integral.

**More detail:** The result is the incomplete first kind F(phi | m) [elliptic integral](https://en.wikipedia.org/wiki/Elliptic_integral). It uses RF with arguments from the sine and cosine of the angle. The code reduces the angle to a small range first when needed, then applies the [Carlson symmetric forms](https://en.wikipedia.org/wiki/Carlson_symmetric_form).

**How it fits:** Use [`ellipk`](#ellipk) for the full range. [`jacobi_arcsn`](#jacobi_arcsn) inverts it.

**Inputs:**
- `phi` (double, radians): Finite; at m = 1, first- and third-kind integrals need |phi| below pi/2.
- `m` (double, none): Finite and at most 1.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It reduces the angle when needed and uses Carlson symmetric integrals.

**Sources:** `dlmf` (read directly); `carlson1995` (not read yet). Method: `docs/methods/complete.md#ellipf`.

### ellipe_incomplete

**In plain words:** Gives the second-kind elliptic integral up to the angle `phi`. You can use it when you need only part of the complete integral.

**More detail:** The result is the incomplete second kind E(phi | m) [elliptic integral](https://en.wikipedia.org/wiki/Elliptic_integral). It uses RF and RD with arguments from the sine and cosine of the angle. The code reduces the angle to a small range first when needed, then applies the [Carlson symmetric forms](https://en.wikipedia.org/wiki/Carlson_symmetric_form).

**How it fits:** Use [`ellipe`](#ellipe) for the full range. It pairs with [`ellipf`](#ellipf).

**Inputs:**
- `phi` (double, radians): Finite.
- `m` (double, none): Finite and at most 1.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It reduces the angle when needed and uses Carlson symmetric integrals.

**Sources:** `dlmf` (read directly); `carlson1995` (not read yet). Method: `docs/methods/complete.md#ellipe_incomplete`.

### ellippi

**In plain words:** Gives the third-kind elliptic integral over a complete quarter period.

**More detail:** The result is the complete third kind Pi(n | m) [elliptic integral](https://en.wikipedia.org/wiki/Elliptic_integral). It uses RF and RJ. The code reduces the angle to a small range first when needed, then applies the [Carlson symmetric forms](https://en.wikipedia.org/wiki/Carlson_symmetric_form).

**How it fits:** Use [`ellippi_incomplete`](#ellippi_incomplete) when the arc ends at an angle. See [`ellipk`](#ellipk) for the first kind.

**Inputs:**
- `n` (double, none): Finite and below 1.
- `m` (double, none): Finite and below 1.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It reduces the angle when needed and uses Carlson symmetric integrals.

**Sources:** `dlmf` (read directly); `carlson1995` (not read yet). Method: `docs/methods/complete.md#ellippi`.

### ellippi_incomplete

**In plain words:** Gives the third-kind elliptic integral up to the angle `phi`. You can use it when you need only part of the complete integral.

**More detail:** The result is the incomplete third kind Pi(n; phi | m) [elliptic integral](https://en.wikipedia.org/wiki/Elliptic_integral). It uses RF and RJ with arguments from the sine and cosine of the angle. The code reduces the angle to a small range first when needed, then applies the [Carlson symmetric forms](https://en.wikipedia.org/wiki/Carlson_symmetric_form).

**How it fits:** Use [`ellippi`](#ellippi) for the full range. It builds on [`carlson_rj`](#carlson_rj).

**Inputs:**
- `n` (double, none): Finite and below 1.
- `phi` (double, radians): Finite; at m = 1, first- and third-kind integrals need |phi| below pi/2.
- `m` (double, none): Finite and at most 1.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It reduces the angle when needed and uses Carlson symmetric integrals.

**Sources:** `dlmf` (read directly); `carlson1995` (not read yet). Method: `docs/methods/complete.md#ellippi_incomplete`.

### jacobi_sn_cn_dn_any_m

**In plain words:** Gives the three Jacobi values sn, cn and dn for any finite parameter `m`. Use it when `m` can lie outside 0 to 1.

**More detail:** The result is sn, cn and dn of the [Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions) for any real `m`, including negative `m` and `m` above 1. The code maps the parameter into 0 to 1 with a known transformation, then applies the [descending Landen transformation](https://en.wikipedia.org/wiki/Landen%27s_transformation). It then maps the answer back to the original `m`.

**How it fits:** Use [`jacobi_sn_cn_dn`](#jacobi_sn_cn_dn) when `m` is in 0 to 1: it has fewer steps. Use [`jacobi_sn_cn_dn_complex`](#jacobi_sn_cn_dn_complex) for a complex argument.

**Inputs:**
- `u` (double, none): Finite; its scaled value must also be finite.
- `m` (double, none): Any finite number.

**Result:** Fields `sn`, `cn` and `dn` are the three real Jacobi values, each a real number. No unit.

**It fails when:** An input violates these limits, or the Landen iteration reaches its limit.

**Method:** It transforms the parameter into 0 to 1 and uses the descending Landen method.

**Sources:** `dlmf` (read directly). Method: `docs/methods/jacobi.md#jacobi_sn_cn_dn_any_m`.

### jacobi_sn_any_m

**In plain words:** Gives the Jacobi sn value for any finite parameter `m`. Use it when `m` can lie outside 0 to 1.

**More detail:** The result is sn of the [Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions) for any real `m`, including negative `m` and `m` above 1. The code maps the parameter into 0 to 1 with a known transformation, then applies the [descending Landen transformation](https://en.wikipedia.org/wiki/Landen%27s_transformation). It then maps the answer back to the original `m`.

**How it fits:** Use [`jacobi_sn`](#jacobi_sn) when `m` is in 0 to 1: it has fewer steps. Use [`jacobi_sn_complex`](#jacobi_sn_complex) for a complex argument.

**Inputs:**
- `u` (double, none): Finite; its scaled value must also be finite.
- `m` (double, none): Any finite number.

**Result:** The real Jacobi sn value. No unit.

**It fails when:** An input violates these limits, or the Landen iteration reaches its limit.

**Method:** It transforms the parameter into 0 to 1 and uses the descending Landen method.

**Sources:** `dlmf` (read directly). Method: `docs/methods/jacobi.md#jacobi_sn_any_m`.

### jacobi_cn_any_m

**In plain words:** Gives the Jacobi cn value for any finite parameter `m`. Use it when `m` can lie outside 0 to 1.

**More detail:** The result is cn of the [Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions) for any real `m`, including negative `m` and `m` above 1. The code maps the parameter into 0 to 1 with a known transformation, then applies the [descending Landen transformation](https://en.wikipedia.org/wiki/Landen%27s_transformation). It then maps the answer back to the original `m`.

**How it fits:** Use [`jacobi_cn`](#jacobi_cn) when `m` is in 0 to 1: it has fewer steps. Use [`jacobi_cn_complex`](#jacobi_cn_complex) for a complex argument.

**Inputs:**
- `u` (double, none): Finite; its scaled value must also be finite.
- `m` (double, none): Any finite number.

**Result:** The real Jacobi cn value. No unit.

**It fails when:** An input violates these limits, or the Landen iteration reaches its limit.

**Method:** It transforms the parameter into 0 to 1 and uses the descending Landen method.

**Sources:** `dlmf` (read directly). Method: `docs/methods/jacobi.md#jacobi_cn_any_m`.

### jacobi_dn_any_m

**In plain words:** Gives the Jacobi dn value for any finite parameter `m`. Use it when `m` can lie outside 0 to 1.

**More detail:** The result is dn of the [Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions) for any real `m`, including negative `m` and `m` above 1. The code maps the parameter into 0 to 1 with a known transformation, then applies the [descending Landen transformation](https://en.wikipedia.org/wiki/Landen%27s_transformation). It then maps the answer back to the original `m`.

**How it fits:** Use [`jacobi_dn`](#jacobi_dn) when `m` is in 0 to 1: it has fewer steps. Use [`jacobi_dn_complex`](#jacobi_dn_complex) for a complex argument.

**Inputs:**
- `u` (double, none): Finite; its scaled value must also be finite.
- `m` (double, none): Any finite number.

**Result:** The real Jacobi dn value. No unit.

**It fails when:** An input violates these limits, or the Landen iteration reaches its limit.

**Method:** It transforms the parameter into 0 to 1 and uses the descending Landen method.

**Sources:** `dlmf` (read directly). Method: `docs/methods/jacobi.md#jacobi_dn_any_m`.

### jacobi_arcsn

**In plain words:** Finds the real argument whose Jacobi sn value is `x`. It gives the principal inverse, which selects one answer when many answers are possible.

**More detail:** The result is the inverse of the [Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions): it finds `u` from an `sn` value. The code turns the value into an angle and evaluates the incomplete first-kind integral [`ellipf`](#ellipf) there. The Result paragraph gives the range of `u`. At `m` = 1 the end point has no finite result.

**How it fits:** It undoes [`jacobi_sn`](#jacobi_sn). It builds on [`ellipf`](#ellipf).

**Inputs:**
- `x` (double, none): Finite, from -1 to 1.
- `m` (double, none): Finite, from 0 to 1.

**Result:** The argument u, in [-K, K]. At m = 1, a singular endpoint has no finite result. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It converts the value to an angle and evaluates the incomplete first-kind integral.

**Sources:** `dlmf` (read directly). Method: `docs/methods/jacobi.md#jacobi_arcsn`.

### jacobi_arccn

**In plain words:** Finds the real argument whose Jacobi cn value is `x`. It gives the principal inverse, which selects one answer when many answers are possible.

**More detail:** The result is the inverse of the [Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions): it finds `u` from a `cn` value. The code turns the value into an angle and evaluates the incomplete first-kind integral [`ellipf`](#ellipf) there. The Result paragraph gives the range of `u`. At `m` = 1 the end point has no finite result.

**How it fits:** It undoes [`jacobi_cn`](#jacobi_cn). It builds on [`ellipf`](#ellipf).

**Inputs:**
- `x` (double, none): Finite, from -1 to 1.
- `m` (double, none): Finite, from 0 to 1.

**Result:** The argument u, in [0, 2K]. At m = 1, a singular endpoint has no finite result. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It converts the value to an angle and evaluates the incomplete first-kind integral.

**Sources:** `dlmf` (read directly). Method: `docs/methods/jacobi.md#jacobi_arccn`.

### jacobi_arcdn

**In plain words:** Finds the real argument whose Jacobi dn value is `x`. It gives the principal inverse, which selects one answer when many answers are possible.

**More detail:** The result is the inverse of the [Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions): it finds `u` from a `dn` value. The code turns the value into an angle and evaluates the incomplete first-kind integral [`ellipf`](#ellipf) there. The Result paragraph gives the range of `u`. At `m` = 1 the end point has no finite result.

**How it fits:** It undoes [`jacobi_dn`](#jacobi_dn). It builds on [`ellipf`](#ellipf).

**Inputs:**
- `x` (double, none): Finite, from sqrt(1 - m) to 1.
- `m` (double, none): Finite, above 0 and at most 1.

**Result:** The argument u, in [0, K]. At m = 1, a singular endpoint has no finite result. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It converts the value to an angle and evaluates the incomplete first-kind integral.

**Sources:** `dlmf` (read directly). Method: `docs/methods/jacobi.md#jacobi_arcdn`.

### jacobi_epsilon

**In plain words:** Gives the second-kind integral at the Jacobi amplitude. Use it to integrate the square of dn.

**More detail:** The result is the Jacobi epsilon function: the incomplete second-kind [elliptic integral](https://en.wikipedia.org/wiki/Elliptic_integral) E at the amplitude of `u`. It is the integral of dn squared. The code evaluates E(am(`u` | `m`) | `m`).

**How it fits:** It builds on [`jacobi_am`](#jacobi_am) and [`ellipe_incomplete`](#ellipe_incomplete). It is part of [`jacobi_zeta`](#jacobi_zeta).

**Inputs:**
- `u` (double, none): Finite.
- `m` (double, none): Finite, from 0 to 1.

**Result:** The real Jacobi epsilon value. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It evaluates E(am(u | m) | m).

**Sources:** `dlmf` (read directly). Method: `docs/methods/jacobi.md#jacobi_epsilon`.

### jacobi_zeta

**In plain words:** Gives the part of Jacobi epsilon left after its linear term is removed. Use it in formulas for elliptic waves.

**More detail:** The result is the [Jacobi zeta function](https://en.wikipedia.org/wiki/Jacobi_zeta_function), the part of epsilon that is not a straight line in `u`. It equals E(am(`u`)) - `u` * E(m) / K(m). At `m` = 1 the code uses a ratio of 0.

**How it fits:** It builds on [`jacobi_epsilon`](#jacobi_epsilon), [`ellipe`](#ellipe) and [`ellipk`](#ellipk).

**Inputs:**
- `u` (double, none): Finite.
- `m` (double, none): Finite, from 0 to 1.

**Result:** The real Jacobi zeta value. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It evaluates E(am(u | m) | m) and subtracts u E(m)/K(m), with a zero ratio at m = 1.

**Sources:** `dlmf` (read directly). Method: `docs/methods/jacobi.md#jacobi_zeta`.

### eisenstein_e2

**In plain words:** Gives the Eisenstein series E2 at `tau`. You need it for formulas that include a correction under a modular step.

**More detail:** The result is the [Eisenstein series](https://en.wikipedia.org/wiki/Eisenstein_series) E2. E2 is not a true modular function: it gets an extra term when `tau` moves by the [modular group](https://en.wikipedia.org/wiki/Modular_group). The code reduces `tau` into the [fundamental domain](https://en.wikipedia.org/wiki/Fundamental_domain), sums the series there, and adds the correction term.

**How it fits:** It is the odd one among [`eisenstein_e4`](#eisenstein_e4) and [`eisenstein_e6`](#eisenstein_e6), which need no extra term.

**Inputs:**
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It reduces tau and sums the E2 series with its modular correction.

**Sources:** `dlmf` (not read yet). Method: `docs/methods/eta.md#eisenstein_e2`.

### weierstrass_g2

**In plain words:** Gives the lattice value g2 for periods 1 and `tau`. Use it as a coefficient in the equation for the Weierstrass function.

**More detail:** The result is the invariant g2 of the lattice with periods 1 and `tau`. The invariants fix the [Weierstrass elliptic function](https://en.wikipedia.org/wiki/Weierstrass_elliptic_function). The code scales the [Eisenstein series](https://en.wikipedia.org/wiki/Eisenstein_series) E4 by a constant.

**How it fits:** It builds on [`eisenstein_e4`](#eisenstein_e4). Use it with [`weierstrass_g3`](#weierstrass_g3) to describe the lattice of [`weierstrass_p`](#weierstrass_p).

**Inputs:**
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It scales the Eisenstein series E4.

**Sources:** `dlmf` (not read yet). Method: `docs/methods/modular.md#weierstrass_g2`.

### weierstrass_g3

**In plain words:** Gives the lattice value g3 for periods 1 and `tau`. Use it with g2 in the equation for the Weierstrass function.

**More detail:** The result is the invariant g3 of the lattice with periods 1 and `tau`. With g2 it fixes the [Weierstrass elliptic function](https://en.wikipedia.org/wiki/Weierstrass_elliptic_function). The code scales the [Eisenstein series](https://en.wikipedia.org/wiki/Eisenstein_series) E6 by a constant.

**How it fits:** It builds on [`eisenstein_e6`](#eisenstein_e6). Use it with [`weierstrass_g2`](#weierstrass_g2).

**Inputs:**
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It scales the Eisenstein series E6.

**Sources:** `dlmf` (not read yet). Method: `docs/methods/modular.md#weierstrass_g3`.

### weierstrass_p

**In plain words:** Gives the Weierstrass p value at `z` for periods 1 and `tau`. It is an elliptic function with a double pole at each lattice point.

**More detail:** The result is the [Weierstrass elliptic function](https://en.wikipedia.org/wiki/Weierstrass_elliptic_function) P(`z`; `tau`): a function with a double [pole](https://en.wikipedia.org/wiki/Pole_(complex_analysis)) at each lattice point. The lattice has the periods 1 and `tau`. The code reduces the lattice with the [modular group](https://en.wikipedia.org/wiki/Modular_group) and evaluates theta values (each a [theta function](https://en.wikipedia.org/wiki/Theta_function) value).

**How it fits:** It is the base of [`weierstrass_p_prime`](#weierstrass_p_prime) and [`weierstrass_zeta`](#weierstrass_zeta). Use [`weierstrass_g2`](#weierstrass_g2) and [`weierstrass_g3`](#weierstrass_g3) for its invariants.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite; avoid lattice points a + b*tau for integers a and b.
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It reduces the lattice and uses theta values.

**Sources:** `dlmf` (read directly). Method: `docs/methods/modular.md#weierstrass_p`.

### weierstrass_p_prime

**In plain words:** Gives the rate of change of Weierstrass p with `z`. It uses periods 1 and `tau`.

**More detail:** The result is the derivative of the [Weierstrass elliptic function](https://en.wikipedia.org/wiki/Weierstrass_elliptic_function), which has a triple [pole](https://en.wikipedia.org/wiki/Pole_(complex_analysis)) at each lattice point. The lattice has the periods 1 and `tau`. The code reduces the lattice with the [modular group](https://en.wikipedia.org/wiki/Modular_group) and evaluates theta values (each a [theta function](https://en.wikipedia.org/wiki/Theta_function) value).

**How it fits:** It is the derivative of [`weierstrass_p`](#weierstrass_p). It uses the same lattice.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite; avoid lattice points a + b*tau for integers a and b.
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It reduces the lattice and uses theta values.

**Sources:** `dlmf` (read directly). Method: `docs/methods/modular.md#weierstrass_p_prime`.

### weierstrass_zeta

**In plain words:** Gives the Weierstrass zeta value at `z` for periods 1 and `tau`. Its rate of change is minus Weierstrass p.

**More detail:** The result is the Weierstrass zeta function, the negative integral of the [Weierstrass elliptic function](https://en.wikipedia.org/wiki/Weierstrass_elliptic_function). It is not periodic: it gains a constant when `z` moves by a lattice step. The lattice has the periods 1 and `tau`. The code reduces the lattice with the [modular group](https://en.wikipedia.org/wiki/Modular_group) and evaluates theta values and a theta derivative (each a [theta function](https://en.wikipedia.org/wiki/Theta_function) value).

**How it fits:** It pairs with [`weierstrass_p`](#weierstrass_p) and [`weierstrass_sigma`](#weierstrass_sigma).

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite; avoid lattice points a + b*tau for integers a and b.
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It reduces the lattice and uses theta values and a theta derivative.

**Sources:** `dlmf` (read directly). Method: `docs/methods/modular.md#weierstrass_zeta`.

### weierstrass_sigma

**In plain words:** Gives the Weierstrass sigma value at `z` for periods 1 and `tau`. It is zero at lattice points and approaches `z` near zero.

**More detail:** The result is the Weierstrass sigma function, whose zeros are the lattice points. Its log-derivative is the zeta function. The lattice has the periods 1 and `tau`. The code reduces the lattice with the [modular group](https://en.wikipedia.org/wiki/Modular_group) and evaluates theta values and a theta derivative (each a [theta function](https://en.wikipedia.org/wiki/Theta_function) value).

**How it fits:** It builds on [`weierstrass_zeta`](#weierstrass_zeta). See [`weierstrass_p`](#weierstrass_p) for the elliptic function.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite; lattice points give zero.
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It reduces the lattice and uses theta values and a theta derivative.

**Sources:** `dlmf` (read directly). Method: `docs/methods/modular.md#weierstrass_sigma`.

### theta1_prime

**In plain words:** Gives the rate of change of theta 1 with `z`. Use it when you need a derivative in a theta formula.

**More detail:** The result is the derivative of the [theta function](https://en.wikipedia.org/wiki/Theta_function) of kind 1 with respect to `z`. The derivative is the rate at which the function changes. The code differentiates the [series](https://en.wikipedia.org/wiki/Series_(mathematics)) term by term and restores the factors that argument reduction takes out.

**How it fits:** It pairs with [`theta1`](#theta1). The functions [`weierstrass_zeta`](#weierstrass_zeta) and [`weierstrass_sigma`](#weierstrass_sigma) use such derivatives.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite.
- `q` (rm_elliptic_complex, none): Both parts finite; size at most 0.6.

**Result:** Fields `re` and `im` are the real and imaginary parts of the derivative, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It differentiates the theta series and restores the factors from argument reduction.

**Sources:** `dlmf` (read directly). Method: `docs/methods/theta.md#theta1_prime`.

### theta2_prime

**In plain words:** Gives the rate of change of theta 2 with `z`. Use it when you need a derivative in a theta formula.

**More detail:** The result is the derivative of the [theta function](https://en.wikipedia.org/wiki/Theta_function) of kind 2 with respect to `z`. The derivative is the rate at which the function changes. The code differentiates the [series](https://en.wikipedia.org/wiki/Series_(mathematics)) term by term and restores the factors that argument reduction takes out.

**How it fits:** It pairs with [`theta2`](#theta2). The functions [`weierstrass_zeta`](#weierstrass_zeta) and [`weierstrass_sigma`](#weierstrass_sigma) use such derivatives.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite.
- `q` (rm_elliptic_complex, none): Both parts finite; size at most 0.6.

**Result:** Fields `re` and `im` are the real and imaginary parts of the derivative, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It differentiates the theta series and restores the factors from argument reduction.

**Sources:** `dlmf` (read directly). Method: `docs/methods/theta.md#theta2_prime`.

### theta3_prime

**In plain words:** Gives the rate of change of theta 3 with `z`. Use it when you need a derivative in a theta formula.

**More detail:** The result is the derivative of the [theta function](https://en.wikipedia.org/wiki/Theta_function) of kind 3 with respect to `z`. The derivative is the rate at which the function changes. The code differentiates the [series](https://en.wikipedia.org/wiki/Series_(mathematics)) term by term and restores the factors that argument reduction takes out.

**How it fits:** It pairs with [`theta3`](#theta3). The functions [`weierstrass_zeta`](#weierstrass_zeta) and [`weierstrass_sigma`](#weierstrass_sigma) use such derivatives.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite.
- `q` (rm_elliptic_complex, none): Both parts finite; size at most 0.6.

**Result:** Fields `re` and `im` are the real and imaginary parts of the derivative, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It differentiates the theta series and restores the factors from argument reduction.

**Sources:** `dlmf` (read directly). Method: `docs/methods/theta.md#theta3_prime`.

### theta4_prime

**In plain words:** Gives the rate of change of theta 4 with `z`. Use it when you need a derivative in a theta formula.

**More detail:** The result is the derivative of the [theta function](https://en.wikipedia.org/wiki/Theta_function) of kind 4 with respect to `z`. The derivative is the rate at which the function changes. The code differentiates the [series](https://en.wikipedia.org/wiki/Series_(mathematics)) term by term and restores the factors that argument reduction takes out.

**How it fits:** It pairs with [`theta4`](#theta4). The functions [`weierstrass_zeta`](#weierstrass_zeta) and [`weierstrass_sigma`](#weierstrass_sigma) use such derivatives.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite.
- `q` (rm_elliptic_complex, none): Both parts finite; size at most 0.6.

**Result:** Fields `re` and `im` are the real and imaginary parts of the derivative, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It differentiates the theta series and restores the factors from argument reduction.

**Sources:** `dlmf` (read directly). Method: `docs/methods/theta.md#theta4_prime`.

### theta_tau

**In plain words:** Gives all four theta values from the point `tau`. Use it when the nome is too large for the functions that take `q` directly.

**More detail:** The result is all four [theta function](https://en.wikipedia.org/wiki/Theta_function) values for the nome of `tau`, so the series are summed in one pass. The nome is exp(i*pi*`tau`), and the code uses the continuous root exp(i*pi*`tau`/4) so that the value does not jump. It first moves `tau` with the [modular group](https://en.wikipedia.org/wiki/Modular_group).

**How it fits:** It is the `tau` form of [`theta1`](#theta1) to [`theta4`](#theta4). [`weierstrass_p`](#weierstrass_p) uses the same kind of values.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite.
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `theta1`, `theta2`, `theta3` and `theta4` hold the four values. Each is a complex number with real part `re` and imaginary part `im`. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It transforms tau and sums the theta series with the continuous root exp(i*pi*tau/4).

**Sources:** `dlmf` (read directly). Method: `docs/methods/theta.md#theta_tau`.

## Curves over prime fields

These functions work on the curve y^2 = x^3 + a x + b with whole-number a and b, over the field with p elements (p prime, 5 or more, below 2^62), and on Frobenius traces and L-series. They have a double form only. They are not constant time: do not use them for cryptography.

### curve_discriminant

**In plain words:** Gives the discriminant of the curve y^2 = x^3 + a x + b as an exact whole number. A curve is smooth when this number is not 0.

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

**More detail:** The value is -16 (4 a^3 + 27 b^2), kept as an exact whole number. The curve is smooth only when it is not 0 modulo p.

**How it fits:** Call [`curve_j_invariant`](#curve_j_invariant) or [`curve_is_on_curve`](#curve_is_on_curve) for a related step.

### curve_j_invariant

**In plain words:** Gives the j-invariant of the curve y^2 = x^3 + a x + b as a double. Two curves over the complex numbers are the same shape when their j-invariants are equal.

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

**More detail:** The j-invariant is 1728 times 4 a^3 over the discriminant term. Equal values mean the same curve shape over the algebraic closure.

**How it fits:** Call [`curve_j_invariant_fraction`](#curve_j_invariant_fraction) or [`curve_discriminant`](#curve_discriminant) for a related step.

### curve_j_invariant_fraction

**In plain words:** Gives the j-invariant of the curve as a reduced fraction of two exact whole numbers. The denominator is above 0.

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

**More detail:** This gives the j-invariant as an exact fraction. Use it when a rounded double is not enough.

**How it fits:** Call [`curve_j_invariant`](#curve_j_invariant) or [`curve_discriminant`](#curve_discriminant) for a related step.

### curve_is_on_curve

**In plain words:** Tells if a point is on the curve y^2 = x^3 + a x + b over the field with p elements. The answer is 1 for yes and 0 for no.

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

**More detail:** The test puts the point into y^2 = x^3 + a x + b modulo p. The point at infinity is always on the curve.

**How it fits:** Call [`curve_add`](#curve_add) or [`curve_neg`](#curve_neg) for a related step.

### curve_neg

**In plain words:** Gives the negative of a point of the curve over the field with p elements. The negative has the same x and the opposite y.

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

**More detail:** The negative of the point (x, y) is (x, -y) modulo p. The point at infinity is its own negative.

**How it fits:** Call [`curve_add`](#curve_add) or [`curve_is_on_curve`](#curve_is_on_curve) for a related step.

### curve_add

**In plain words:** Adds two points of the curve over the field with p elements by the chord and tangent rule. The point at infinity is the zero.

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

**More detail:** The chord and tangent rule adds two points of the curve. The result is again a point of the curve, and the point at infinity is the zero.

**How it fits:** Call [`curve_double`](#curve_double) or [`curve_neg`](#curve_neg) for a related step.

### curve_double

**In plain words:** Gives twice a point of the curve over the field with p elements.

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

**More detail:** This adds a point to itself with the tangent rule. It is the same as adding the point twice with the add function.

**How it fits:** Call [`curve_add`](#curve_add) or [`curve_scalar_mul`](#curve_scalar_mul) for a related step.

### curve_scalar_mul

**In plain words:** Gives the point k times P on the curve over the field with p elements. For k = 0 the answer is the point at infinity.

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

**More detail:** The multiple k P is found with repeated doubling and adding. The number of steps grows with the bit length of k.

**How it fits:** Call [`curve_double`](#curve_double) or [`curve_add`](#curve_add) for a related step.

### curve_point_count

**In plain words:** Counts the points of the curve over the field with p elements, with the point at infinity. It picks the Legendre sum for small p and baby steps and giant steps for large p.

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

**More detail:** The count includes the point at infinity. It is the exact number of points of the curve over the field of p elements.

**How it fits:** Call [`curve_point_count_legendre`](#curve_point_count_legendre) or [`curve_point_count_bsgs`](#curve_point_count_bsgs) for a related step.

### curve_point_count_legendre

**In plain words:** Counts the points of the curve over the field with p elements by the sum of Legendre symbols. It is slow for large p.

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

**More detail:** The count is p + 1 plus the sum of Legendre symbols of x^3 + a x + b. The work grows in step with p, so use it for small p.

**How it fits:** Call [`curve_point_count`](#curve_point_count) or [`curve_point_count_bsgs`](#curve_point_count_bsgs) for a related step.

### curve_point_count_bsgs

**In plain words:** Counts the points of the curve over the field with p elements by baby steps and giant steps. It can give no_convergence for a very small p.

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

**More detail:** This uses the baby-step giant-step search in the Hasse interval. It needs a caller work buffer of the size that the work length function gives.

**How it fits:** Call [`curve_point_count_work_len`](#curve_point_count_work_len) or [`curve_point_count`](#curve_point_count) for a related step.

### curve_point_count_work_len

**In plain words:** Gives the number of 64-bit values of work memory that the point count needs for the prime p. You give that memory to the count.

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

**More detail:** This gives the number of entries that the work buffer of the baby-step giant-step count needs. Ask for it before you call that count.

**How it fits:** Call [`curve_point_count_bsgs`](#curve_point_count_bsgs) or [`curve_point_count`](#curve_point_count) for a related step.

### curve_is_prime

**In plain words:** Tells if a whole number is prime. The answer is 1 for yes and 0 for no.

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

**More detail:** The test says if a whole number is prime. The point-count functions need a prime p, and this lets a caller check it first.

**How it fits:** Call [`curve_point_count`](#curve_point_count) or [`frobenius_trace`](#frobenius_trace) for a related step.

### frobenius_trace

**In plain words:** Gives the Frobenius trace a_p = p + 1 - count from the number of points. The trace must not be larger than 2 sqrt(p) in size.

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

**More detail:** The trace is a = p + 1 - N, where N is the point count. By the Hasse bound its size is at most 2 times the square root of p.

**How it fits:** Call [`curve_point_count`](#curve_point_count) or [`sato_tate_angle`](#sato_tate_angle) for a related step.

**Sources:** definition in the method page. Method: `docs/methods/curve.md#frobenius_trace`.

### sato_tate_angle

**In plain words:** Gives the angle whose cosine is a_p / (2 sqrt(p)), in radians. Over many primes these angles follow the Sato-Tate law.

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

**More detail:** The angle theta has cos(theta) = a over 2 times the square root of p. It lies in the range 0 to pi.

**How it fits:** Call [`frobenius_trace`](#frobenius_trace) or [`euler_factor`](#euler_factor) for a related step.

**Sources:** definition in the method page. Method: `docs/methods/curve.md#sato_tate_angle`.

### euler_factor

**In plain words:** Gives the local factor of the L-series at the prime p and the real number s. Give good = 1 for a prime of good reduction and 0 for a bad prime.

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

**More detail:** The factor is the local part of the L-series at the prime p. It is built from the trace a and the prime p.

**How it fits:** Call [`frobenius_trace`](#frobenius_trace) or [`l_series`](#l_series) for a related step.

**Sources:** definition in the method page. Method: `docs/methods/curve.md#euler_factor`.

### l_coefficients

**In plain words:** Builds the coefficients a(1) to a(n) of the L-series from the traces at the primes. Index i stands for the number i + 1.

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

**More detail:** This gives the coefficients of the Dirichlet series of the curve up to a limit. They are built from the traces at the good primes.

**How it fits:** Call [`l_series`](#l_series) or [`euler_factor`](#euler_factor) for a related step.

### l_series

**In plain words:** Adds up a(n) n^(-s) for the given coefficients and gives a bound of the part that is left out. The bound is infinite when none is known.

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

**More detail:** This sums the Dirichlet series of the curve at a point s with the coefficients up to a limit. The sum converges only for s with a large real part.

**How it fits:** Call [`l_coefficients`](#l_coefficients) or [`l_value_at_1`](#l_value_at_1) for a related step.

### l_value_at_1

**In plain words:** Gives the value of the L-series at s = 1 from the coefficients, the conductor and the root number (1 or -1).

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

**More detail:** This gives an estimate of the L-series at s = 1. The result depends on the number of coefficients used.

**How it fits:** Call [`l_series`](#l_series) or [`l_coefficients`](#l_coefficients) for a related step.

### ellipk_batch

**In plain words:** Fill a table with the values of `ellipk`, one value for each input row.

**Inputs:** Equally sized input and writable output tables of doubles.

**Result:** Scalar values in input order, with NaN at failed rows.

**It fails when:** Lengths differ, or a scalar call fails. The first failing row is reported.

**Method:** Call the scalar function once for each row.

**More detail:** All rows are processed after an element error. Length errors leave the output unchanged. Successful rows retain every scalar bit.

**How it fits:** Use [`ellipk`](#ellipk) for one row, or this adapter for a table.

**Sources:** definition in the method page. Method: `docs/methods/batch.md#ellipk_batch`.

### ellipe_batch

**In plain words:** Fill a table with the values of `ellipe`, one value for each input row.

**Inputs:** Equally sized input and writable output tables of doubles.

**Result:** Scalar values in input order, with NaN at failed rows.

**It fails when:** Lengths differ, or a scalar call fails. The first failing row is reported.

**Method:** Call the scalar function once for each row.

**More detail:** All rows are processed after an element error. Length errors leave the output unchanged. Successful rows retain every scalar bit.

**How it fits:** Use [`ellipe`](#ellipe) for one row, or this adapter for a table.

**Sources:** definition in the method page. Method: `docs/methods/batch.md#ellipe_batch`.

### nome_batch

**In plain words:** Fill a table with the values of `nome`, one value for each input row.

**Inputs:** Equally sized input and writable output tables of doubles.

**Result:** Scalar values in input order, with NaN at failed rows.

**It fails when:** Lengths differ, or a scalar call fails. The first failing row is reported.

**Method:** Call the scalar function once for each row.

**More detail:** All rows are processed after an element error. Length errors leave the output unchanged. Successful rows retain every scalar bit.

**How it fits:** Use [`nome`](#nome) for one row, or this adapter for a table.

**Sources:** definition in the method page. Method: `docs/methods/batch.md#nome_batch`.

### parameter_from_nome_batch

**In plain words:** Fill a table with the values of `parameter_from_nome`, one value for each input row.

**Inputs:** Equally sized input and writable output tables of doubles.

**Result:** Scalar values in input order, with NaN at failed rows.

**It fails when:** Lengths differ, or a scalar call fails. The first failing row is reported.

**Method:** Call the scalar function once for each row.

**More detail:** All rows are processed after an element error. Length errors leave the output unchanged. Successful rows retain every scalar bit.

**How it fits:** Use [`parameter_from_nome`](#parameter_from_nome) for one row, or this adapter for a table.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->



The [Perl curve and L-series API](../perl.md#curve-and-l-series-functions)
exports the curve functions listed here, plus `curve_point_count_work_len` and
`reduce_max_steps`. Perl uses array references for points (`undef` for infinity),
Math::BigInt for exact invariants, and hash references for L-series values and tails.

**Sources:** definition in the method page. Method: `docs/methods/batch.md#parameter_from_nome_batch`.

