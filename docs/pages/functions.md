# ricemath-elliptic-modular

**Languages:** [Rust](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/perl.md) | [COBOL](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/cobol/README.md) | [Java (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#vb)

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

**Worked example.** A pendulum has length L = 1 m. Gravity is g = 9.80665 m/s². You release it at 90 degrees. Then `m` = sin²(45 degrees) = 0.5. The period is T = 4 sqrt(L/g) K(m). Here `ellipk(0.5)` returns 1.8540746773013717 (the <abbr title="The arithmetic-geometric mean repeatedly averages two numbers until they agree.">AGM</abbr> gives the same value). So T = 4 × 0.319336 × 1.854075 = 2.3682 s. A small swing would take 2π sqrt(L/g) = 2.0064 s. The large swing is slower.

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
- **<abbr title="A complex number with an imaginary part above 0. Modular functions take it as input.">`tau`</abbr>:** A complex number with an imaginary part above 0. Modular functions take it as input.
- **[Modular function](https://en.wikipedia.org/wiki/Modular_function):** A function of `tau` that stays the same, or changes in a known way, when `tau` moves by a modular step.
- **[Fundamental domain](https://en.wikipedia.org/wiki/Fundamental_domain):** A small region of the upper half plane. Each `tau` has a partner point there.
- **[Dedekind eta](https://en.wikipedia.org/wiki/Dedekind_eta_function):** A function of `tau` that is the base of the discriminant.
- **[Eisenstein series](https://en.wikipedia.org/wiki/Eisenstein_series):** A sum over a lattice (a grid of points). E4 and E6 are the two that this library gives.
- **[Discriminant](https://en.wikipedia.org/wiki/Modular_discriminant):** A number that is zero only when a lattice is not valid. It is not zero in the upper half plane.
- **[Klein j-invariant](https://en.wikipedia.org/wiki/J-invariant):** A number that tells the shape of a lattice. Two lattices of the same shape have the same j.
- **[Radian](https://en.wikipedia.org/wiki/Radian):** A unit of angle. A half turn is pi radians.
- **[AGM](https://en.wikipedia.org/wiki/Arithmetic%E2%80%93geometric_mean):** The arithmetic-geometric mean: a way to find a number by averaging two numbers again and again.
- **[`Result`](https://en.wikipedia.org/wiki/Result_type):** The Rust type that holds a value or an error. Every function here returns it.

- **<abbr title="A lattice is a repeating grid of points in the plane.">Lattice</abbr>:** A repeating grid of points. Here `tau` specifies the second direction when the first direction is 1.
- **<abbr title="The period is the time needed for one full repeating motion.">Period</abbr>:** The time for a pendulum to return to the same position and direction.
- **<abbr title="An incomplete integral stops at a supplied angle instead of covering the full standard range.">Incomplete integral</abbr>:** An elliptic integral that ends at an input angle.
- **<abbr title="Carlson forms express elliptic integrals with arguments that can be exchanged without changing the value.">Carlson forms</abbr>:** Symmetric forms of elliptic integrals, such as `carlson_rf` and `carlson_rd`.
- **[Weierstrass function](https://en.wikipedia.org/wiki/Weierstrass_elliptic_function):** A function that repeats along two independent lattice directions.
- **<abbr title="The upper half plane consists of complex numbers with a positive imaginary part.">Upper half plane</abbr>:** The allowed region for `tau`.

## How the parts fit together

- **Groups.** The library has eight groups: integrals, nome, real and complex Jacobi functions, theta functions, modular functions, the modular group and additional functions.
- **Real path.** Start with `m`. Call [`ellipk`](#ellipk) or [`ellipe`](#ellipe) for the full integral. Supply `u` as well to [`jacobi_sn_cn_dn`](#jacobi_sn_cn_dn) for the three Jacobi values at once. [`jacobi_am`](#jacobi_am) returns the amplitude angle in radians.
- **Theta path.** Call [`nome`](#nome-1) to turn `m` into `q`. Use [`parameter_from_nome`](#parameter_from_nome) to go back. Pass `Complex::from_real(q)` and a complex argument `z` to [`theta1`](#theta1) through [`theta4`](#theta4). These four functions require the absolute value of `q` to be at most 0.6. The endpoint `nome(1) = 1` is outside that range.
- **Modular path.** Start with `tau` in the upper half plane. Call [`dedekind_eta`](#dedekind_eta), [`eisenstein_e4`](#eisenstein_e4), [`eisenstein_e6`](#eisenstein_e6), [`modular_discriminant`](#modular_discriminant) or [`klein_j`](#klein_j) directly. These functions reduce internally. Call [`reduce_tau`](#reduce_tau) separately when you need its point and transformation data.
- **Output as input.** The real output `q` of `nome` becomes a complex input of the theta functions. After `let reduced = reduce_tau(tau)?`, `reduced.tau` is the reduced point. The other fields describe the transformation. `klein_j(reduced.tau)` gives the same lattice invariant as `klein_j(tau)` within rounding error. Eta, E4, E6 and the discriminant change by their transformation factors, so evaluate them at the original `tau` when you need its values.
- **Alternatives.** Use `jacobi_sn_cn_dn` when you need all three values. Use [`jacobi_sn`](#jacobi_sn), [`jacobi_cn`](#jacobi_cn) or [`jacobi_dn`](#jacobi_dn) when you need one. Use the `_any_m` forms when `m` is outside 0 to 1. Use the `_complex` forms for complex input.
- **Additional paths.** Use [`ellipe_incomplete`](#ellipe_incomplete) for an arc ending at a supplied angle. Use [`carlson_rf`](#carlson_rf) or [`carlson_rd`](#carlson_rd) for symmetric integral inputs. Use [`weierstrass_p`](#weierstrass_p) with `z` and `tau` for a lattice function.

## Complete elliptic integrals

A complete elliptic integral is a number that measures the length of an arc of an ellipse. The two functions here take the parameter `m`.

### ellipk

**In plain words:** Gives the quarter length of the swing path for a pendulum, in a scaled form. You need it when a problem has an ellipse shape or a large swing. The answer is the complete elliptic integral of the first kind, K.

**Inputs:**
- `m` (the parameter, no unit): a real number. It must be a finite number and not more than 1.

**Result:** A real number greater than 0. It is pi/2 when `m` is 0.

**It fails when:** `m` is not finite or is more than 1. It also fails at `m` = 1, where the value is infinite. It can fail when the iteration does not settle.

**Method:** It uses the arithmetic-geometric mean (AGM): two numbers are averaged again and again until they are equal.

### ellipe

**In plain words:** Gives the arc length of an ellipse, in a scaled form. You need it when you must find how long the curve of an ellipse is. The answer is the complete elliptic integral of the second kind, E.

**Inputs:**
- `m` (the parameter, no unit): a real number. It must be a finite number and not more than 1.

**Result:** A real number. It is pi/2 when `m` is 0 and 1 when `m` is 1.

**It fails when:** `m` is not finite or is more than 1. It can fail when the iteration does not settle.

**Method:** It uses the arithmetic-geometric mean (AGM) with a running sum.

## Nome

The nome is a small number `q` that goes with the parameter `m`. It is the input of the theta functions.

### nome

**In plain words:** Turns the parameter `m` into the nome `q`. You need it when you know `m` and must call a theta function.

**Inputs:**
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A real number `q` from 0 to 1. The ends 0 and 1 give 0 and 1.

**It fails when:** `m` is not a number from 0 to 1.

**Method:** It uses a fast series for `m` up to one half, and the complementary parameter above that.

### parameter_from_nome

**In plain words:** Turns the nome `q` back into the parameter `m`. You need it when you know `q` and must call a Jacobi function.

**Inputs:**
- `q` (the nome, no unit): a real number from 0 to 1, including both.

**Result:** A real number `m` from 0 to 1.

**It fails when:** `q` is not a number from 0 to 1. It can fail when the iteration does not settle.

**Method:** It uses a ratio of theta series, and then a few Newton steps (a repeated guess that gets better each time).

## Real Jacobi functions

The Jacobi functions sn, cn and dn are like sine, cosine and a third wave that go with an ellipse. They describe a pendulum that swings far, and other motion that repeats. The amplitude is the angle in radians.

### jacobi_sn_cn_dn

**In plain words:** Gives the three Jacobi values for one input, in one call. You need it when you want more than one of sn, cn and dn, because it costs less than three calls.

**Inputs:**
- `u` (the argument, no unit): any finite real number.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** Three real numbers: sn, cn and dn.

**It fails when:** `u` is not finite. `m` is not a number from 0 to 1. It can fail when the iteration does not settle.

**Method:** It uses the descending Landen transformation: a chain of steps that makes the problem smaller each time.

### jacobi_sn

**In plain words:** Tells you the sine-like Jacobi value. You need it when you track the position of a swinging pendulum.

**Inputs:**
- `u` (the argument, no unit): any finite real number.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A real number from -1 to 1.

**It fails when:** `u` is not finite. `m` is not a number from 0 to 1.

**Method:** It uses the descending Landen transformation.

### jacobi_cn

**In plain words:** Tells you the cosine-like Jacobi value. You need it when you want the other part of the swing, next to sn.

**Inputs:**
- `u` (the argument, no unit): any finite real number.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A real number from -1 to 1.

**It fails when:** `u` is not finite. `m` is not a number from 0 to 1.

**Method:** It uses the descending Landen transformation.

### jacobi_dn

**In plain words:** Tells you the third Jacobi value, dn. You need it when a formula asks for the rate of change of the angle.

**Inputs:**
- `u` (the argument, no unit): any finite real number.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A real number. It is never less than the square root of 1 - `m`.

**It fails when:** `u` is not finite. `m` is not a number from 0 to 1.

**Method:** It uses the descending Landen transformation.

### jacobi_am

**In plain words:** Tells you the angle of the swing, in radians, that matches the input `u`. You need it when you want an angle and not a position.

**Inputs:**
- `u` (the argument, no unit): any finite real number.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A real number, in radians.

**It fails when:** `u` is not finite. `m` is not a number from 0 to 1.

**Method:** It uses the descending Landen transformation and builds the angle from its steps.

## Complex Jacobi functions

A complex number has two parts: a real part and an imaginary part. These functions work for an input that is a complex number, written `Complex::new(re, im)`.

### jacobi_sn_cn_dn_complex

**In plain words:** Gives the three Jacobi values for a complex input, in one call. You need it when your input has two parts, for example in a wave problem.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** Three complex numbers: sn, cn and dn.

**It fails when:** A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole (a point where the value is infinite). It also fails when the result is not a finite number of the type.

**Method:** It splits the input in two parts and joins the real Jacobi values with an addition formula.

### jacobi_sn_complex

**In plain words:** Tells you the sine-like Jacobi value for a complex input. You need it when the input is a complex number and you want only sn.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A complex number.

**It fails when:** A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole. It also fails when the result is not a finite number of the type.

**Method:** It takes sn from the joined complex values.

### jacobi_cn_complex

**In plain words:** Tells you the cosine-like Jacobi value for a complex input. You need it when the input is a complex number and you want only cn.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A complex number.

**It fails when:** A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole. It also fails when the result is not a finite number of the type.

**Method:** It takes cn from the joined complex values.

### jacobi_dn_complex

**In plain words:** Tells you the third Jacobi value for a complex input. You need it when the input is a complex number and you want only dn.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A complex number.

**It fails when:** A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole. It also fails when the result is not a finite number of the type.

**Method:** It takes dn from the joined complex values.

## Theta functions

Theta functions are sums that repeat in two ways. They are the base for the elliptic functions. They take a point `z` and the nome `q`.

### theta1

**In plain words:** Tells you the value of the theta function number 1 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 1.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `q` (the nome, no unit): a complex number. Its size must be 0.6 or less (`THETA_Q_MAX`).

**Result:** A complex number.

**It fails when:** `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release).

**Method:** It adds the terms of its series until the next term is too small to matter.

### theta2

**In plain words:** Tells you the value of the theta function number 2 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 2.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `q` (the nome, no unit): a complex number. Its size must be 0.6 or less (`THETA_Q_MAX`).

**Result:** A complex number.

**It fails when:** `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release).

**Method:** It adds the terms of its series until the next term is too small to matter.

### theta3

**In plain words:** Tells you the value of the theta function number 3 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 3.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `q` (the nome, no unit): a complex number. Its size must be 0.6 or less (`THETA_Q_MAX`).

**Result:** A complex number.

**It fails when:** `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release).

**Method:** It adds the terms of its series until the next term is too small to matter.

### theta4

**In plain words:** Tells you the value of the theta function number 4 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 4.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `q` (the nome, no unit): a complex number. Its size must be 0.6 or less (`THETA_Q_MAX`).

**Result:** A complex number.

**It fails when:** `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release).

**Method:** It adds the terms of its series until the next term is too small to matter.

## Modular functions

A modular function takes a point `tau` in the upper half of the complex plane. Its value stays the same, or changes in a known way, when `tau` moves by a modular step.

### dedekind_eta

**In plain words:** Tells you the Dedekind eta value at `tau`. You need it when a number problem or a string model asks for eta.

**Inputs:**
- `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.

**Result:** A complex number.

**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.

**Method:** It moves `tau` to the fundamental domain, sums a product, and puts back the root of unity.

### eisenstein_e4

**In plain words:** Tells you the Eisenstein series E4 at `tau`. You need it when you build the j-invariant or the shape of a lattice.

**Inputs:**
- `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.

**Result:** A complex number.

**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.

**Method:** It moves `tau` to the fundamental domain and sums the q-series.

### eisenstein_e6

**In plain words:** Tells you the Eisenstein series E6 at `tau`. You need it next to E4 for the shape of a lattice.

**Inputs:**
- `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.

**Result:** A complex number.

**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.

**Method:** It moves `tau` to the fundamental domain and sums the q-series.

### modular_discriminant

**In plain words:** Tells you the modular discriminant at `tau`. It is zero nowhere in the upper half plane, so you can divide by it.

**Inputs:**
- `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.

**Result:** A complex number.

**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.

**Method:** It moves `tau` to the fundamental domain and uses the q-product.

### klein_j

**In plain words:** Tells you the Klein j-invariant at `tau`. You need it to know if two lattices have the same shape: equal shapes give equal j.

**Inputs:**
- `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.

**Result:** A complex number. It is 1728 at `tau` = i.

**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.

**Method:** It joins E4 and the discriminant in the ratio E4 cubed over the discriminant.

## Modular group

The modular group is the set of steps that move `tau` by a whole-number shift or an inversion. Each step has a matrix of four whole numbers.

### reduce_tau

**In plain words:** Moves `tau` to the point of the same family that is easiest to use. You need it when you want the small, standard point for `tau` and the matrix that gets there.

**Inputs:**
- `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.

**Result:** A `Reduced` value. It holds the new `tau`, the whole numbers `a`, `b`, `c` and `d` of the matrix, and `eta_root`, a whole number from 0 to 23.

**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type,. It also fails when the result is not a finite number of the type.

**Method:** It shifts and inverts `tau` step by step until it lies in the fundamental domain.

### Reduced::automorphy_factor

**In plain words:** Gives the number `c * tau + d` for the matrix of a reduction. You need it when you must undo or check a reduction by hand.

**Inputs:**
- `tau` (a complex number, no unit): the original point that you gave to `reduce_tau`. Both parts must be finite.

**Result:** A complex number.

**It fails when:** It does not return an error.

**Method:** It computes `c * tau + d` with one rounding in the real part.

## Additional functions

### carlson_rf

**In plain words:** Gives the Carlson first-kind RF integral. You can use it to build elliptic integrals from a common set of functions.

**Inputs:**
- `x` (double, none): Finite and at least 0; at most one of x, y and z may be 0.
- `y` (double, none): Finite and at least 0.
- `z` (double, none): Finite and at least 0.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It uses Carlson duplication and a series near equal arguments.

### carlson_rd

**In plain words:** Gives the Carlson second-kind RD integral. You can use it to build elliptic integrals from a common set of functions.

**Inputs:**
- `x` (double, none): Finite and at least 0.
- `y` (double, none): Finite and at least 0.
- `z` (double, none): Finite and above 0; x and y cannot both be 0.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It uses Carlson duplication and a series near equal arguments.

### carlson_rc

**In plain words:** Gives the Carlson degenerate RC integral. You can use it to build elliptic integrals from a common set of functions.

**Inputs:**
- `x` (double, none): Finite and at least 0.
- `y` (double, none): Finite and not 0; negative y selects the Cauchy principal value.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It uses Carlson duplication and a series near equal arguments.

### carlson_rj

**In plain words:** Gives the Carlson third-kind RJ integral. You can use it to build elliptic integrals from a common set of functions.

**Inputs:**
- `x` (double, none): Finite and at least 0; at most one of x, y and z may be 0.
- `y` (double, none): Finite and at least 0.
- `z` (double, none): Finite and at least 0.
- `p` (double, none): Finite and above 0.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It uses Carlson duplication and a series near equal arguments.

### carlson_rg

**In plain words:** Gives the Carlson second-kind RG integral. You can use it to build elliptic integrals from a common set of functions.

**Inputs:**
- `x` (double, none): Finite and at least 0.
- `y` (double, none): Finite and at least 0.
- `z` (double, none): Finite and at least 0.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It combines RF and RD, with separate formulas at zero arguments.

### ellipf

**In plain words:** Gives the first-kind elliptic integral up to the angle `phi`. You can use it when you need only part of the complete integral.

**Inputs:**
- `phi` (double, radians): Finite; at m = 1, first- and third-kind integrals need |phi| below pi/2.
- `m` (double, none): Finite and at most 1.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It reduces the angle when needed and uses Carlson symmetric integrals.

### ellipe_incomplete

**In plain words:** Gives the second-kind elliptic integral up to the angle `phi`. You can use it when you need only part of the complete integral.

**Inputs:**
- `phi` (double, radians): Finite.
- `m` (double, none): Finite and at most 1.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It reduces the angle when needed and uses Carlson symmetric integrals.

### ellippi

**In plain words:** Gives the third-kind elliptic integral over a complete quarter period.

**Inputs:**
- `n` (double, none): Finite and below 1.
- `m` (double, none): Finite and below 1.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It reduces the angle when needed and uses Carlson symmetric integrals.

### ellippi_incomplete

**In plain words:** Gives the third-kind elliptic integral up to the angle `phi`. You can use it when you need only part of the complete integral.

**Inputs:**
- `n` (double, none): Finite and below 1.
- `phi` (double, radians): Finite; at m = 1, first- and third-kind integrals need |phi| below pi/2.
- `m` (double, none): Finite and at most 1.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It reduces the angle when needed and uses Carlson symmetric integrals.

### jacobi_sn_cn_dn_any_m

**In plain words:** Gives the three Jacobi values sn, cn and dn for any finite parameter `m`. Use it when `m` can lie outside 0 to 1.

**Inputs:**
- `u` (double, none): Finite; its scaled value must also be finite.
- `m` (double, none): Any finite number.

**Result:** Fields `sn`, `cn` and `dn` are the three real Jacobi values, each a real number. No unit.

**It fails when:** An input violates these limits, or the Landen iteration reaches its limit.

**Method:** It transforms the parameter into 0 to 1 and uses the descending Landen method.

### jacobi_sn_any_m

**In plain words:** Gives the Jacobi sn value for any finite parameter `m`. Use it when `m` can lie outside 0 to 1.

**Inputs:**
- `u` (double, none): Finite; its scaled value must also be finite.
- `m` (double, none): Any finite number.

**Result:** The real Jacobi sn value. No unit.

**It fails when:** An input violates these limits, or the Landen iteration reaches its limit.

**Method:** It transforms the parameter into 0 to 1 and uses the descending Landen method.

### jacobi_cn_any_m

**In plain words:** Gives the Jacobi cn value for any finite parameter `m`. Use it when `m` can lie outside 0 to 1.

**Inputs:**
- `u` (double, none): Finite; its scaled value must also be finite.
- `m` (double, none): Any finite number.

**Result:** The real Jacobi cn value. No unit.

**It fails when:** An input violates these limits, or the Landen iteration reaches its limit.

**Method:** It transforms the parameter into 0 to 1 and uses the descending Landen method.

### jacobi_dn_any_m

**In plain words:** Gives the Jacobi dn value for any finite parameter `m`. Use it when `m` can lie outside 0 to 1.

**Inputs:**
- `u` (double, none): Finite; its scaled value must also be finite.
- `m` (double, none): Any finite number.

**Result:** The real Jacobi dn value. No unit.

**It fails when:** An input violates these limits, or the Landen iteration reaches its limit.

**Method:** It transforms the parameter into 0 to 1 and uses the descending Landen method.

### jacobi_arcsn

**In plain words:** Finds the real argument whose Jacobi sn value is `x`. It gives the principal inverse, which selects one answer when many answers are possible.

**Inputs:**
- `x` (double, none): Finite, from -1 to 1.
- `m` (double, none): Finite, from 0 to 1.

**Result:** The argument u, in [-K, K]. At m = 1, a singular endpoint has no finite result. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It converts the value to an angle and evaluates the incomplete first-kind integral.

### jacobi_arccn

**In plain words:** Finds the real argument whose Jacobi cn value is `x`. It gives the principal inverse, which selects one answer when many answers are possible.

**Inputs:**
- `x` (double, none): Finite, from -1 to 1.
- `m` (double, none): Finite, from 0 to 1.

**Result:** The argument u, in [0, 2K]. At m = 1, a singular endpoint has no finite result. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It converts the value to an angle and evaluates the incomplete first-kind integral.

### jacobi_arcdn

**In plain words:** Finds the real argument whose Jacobi dn value is `x`. It gives the principal inverse, which selects one answer when many answers are possible.

**Inputs:**
- `x` (double, none): Finite, from sqrt(1 - m) to 1.
- `m` (double, none): Finite, above 0 and at most 1.

**Result:** The argument u, in [0, K]. At m = 1, a singular endpoint has no finite result. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It converts the value to an angle and evaluates the incomplete first-kind integral.

### jacobi_epsilon

**In plain words:** Gives the second-kind integral at the Jacobi amplitude. Use it to integrate the square of dn.

**Inputs:**
- `u` (double, none): Finite.
- `m` (double, none): Finite, from 0 to 1.

**Result:** The real Jacobi epsilon value. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It evaluates E(am(u | m) | m).

### jacobi_zeta

**In plain words:** Gives the part of Jacobi epsilon left after its linear term is removed. Use it in formulas for elliptic waves.

**Inputs:**
- `u` (double, none): Finite.
- `m` (double, none): Finite, from 0 to 1.

**Result:** The real Jacobi zeta value. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It evaluates E(am(u | m) | m) and subtracts u E(m)/K(m), with a zero ratio at m = 1.

### eisenstein_e2

**In plain words:** Gives the Eisenstein series E2 at `tau`. You need it for formulas that include a correction under a modular step.

**Inputs:**
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It reduces tau and sums the E2 series with its modular correction.

### weierstrass_g2

**In plain words:** Gives the lattice value g2 for periods 1 and `tau`. Use it as a coefficient in the equation for the Weierstrass function.

**Inputs:**
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It scales the Eisenstein series E4.

### weierstrass_g3

**In plain words:** Gives the lattice value g3 for periods 1 and `tau`. Use it with g2 in the equation for the Weierstrass function.

**Inputs:**
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It scales the Eisenstein series E6.

### weierstrass_p

**In plain words:** Gives the Weierstrass p value at `z` for periods 1 and `tau`. It is an elliptic function with a double pole at each lattice point.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite; avoid lattice points a + b*tau for integers a and b.
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It reduces the lattice and uses theta values.

### weierstrass_p_prime

**In plain words:** Gives the rate of change of Weierstrass p with `z`. It uses periods 1 and `tau`.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite; avoid lattice points a + b*tau for integers a and b.
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It reduces the lattice and uses theta values.

### weierstrass_zeta

**In plain words:** Gives the Weierstrass zeta value at `z` for periods 1 and `tau`. Its rate of change is minus Weierstrass p.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite; avoid lattice points a + b*tau for integers a and b.
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It reduces the lattice and uses theta values and a theta derivative.

### weierstrass_sigma

**In plain words:** Gives the Weierstrass sigma value at `z` for periods 1 and `tau`. It is zero at lattice points and approaches `z` near zero.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite; lattice points give zero.
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It reduces the lattice and uses theta values and a theta derivative.

### theta1_prime

**In plain words:** Gives the rate of change of theta 1 with `z`. Use it when you need a derivative in a theta formula.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite.
- `q` (rm_elliptic_complex, none): Both parts finite; size at most 0.6.

**Result:** Fields `re` and `im` are the real and imaginary parts of the derivative, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It differentiates the theta series and restores the factors from argument reduction.

### theta2_prime

**In plain words:** Gives the rate of change of theta 2 with `z`. Use it when you need a derivative in a theta formula.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite.
- `q` (rm_elliptic_complex, none): Both parts finite; size at most 0.6.

**Result:** Fields `re` and `im` are the real and imaginary parts of the derivative, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It differentiates the theta series and restores the factors from argument reduction.

### theta3_prime

**In plain words:** Gives the rate of change of theta 3 with `z`. Use it when you need a derivative in a theta formula.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite.
- `q` (rm_elliptic_complex, none): Both parts finite; size at most 0.6.

**Result:** Fields `re` and `im` are the real and imaginary parts of the derivative, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It differentiates the theta series and restores the factors from argument reduction.

### theta4_prime

**In plain words:** Gives the rate of change of theta 4 with `z`. Use it when you need a derivative in a theta formula.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite.
- `q` (rm_elliptic_complex, none): Both parts finite; size at most 0.6.

**Result:** Fields `re` and `im` are the real and imaginary parts of the derivative, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It differentiates the theta series and restores the factors from argument reduction.

### theta_tau

**In plain words:** Gives all four theta values from the point `tau`. Use it when the nome is too large for the functions that take `q` directly.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite.
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `theta1`, `theta2`, `theta3` and `theta4` hold the four values. Each is a complex number with real part `re` and imaginary part `im`. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It transforms tau and sums the theta series with the continuous root exp(i*pi*tau/4).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
