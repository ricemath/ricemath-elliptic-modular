# Methods: curve (src/curve/)

The code uses the short model `y^2 = x^3 + A x + B` (`A`, `B` integers). All sections below start from the general model
`y^2 + a1 x y + a3 y = x^3 + a2 x^2 + a4 x + a6` and put `a1 = a2 = a3 = 0`, `a4 = A`, `a6 = B`.

## Curve::new
Makes the curve and checks that it is not singular.

Derivation: complete the square in the general model: `(2y + a1 x + a3)^2 = 4 x^3 + b2 x^2 + 2 b4 x + b6` with
`b2 = a1^2 + 4 a2`, `b4 = 2 a4 + a1 a3`, `b6 = a3^2 + 4 a6`; also `b8 = a1^2 a6 + 4 a2 a6 - a1 a3 a4 + a2 a3^2 - a4^2`.
The curve is singular exactly when the cubic on the right has a double root, that is, when its discriminant is 0. The
discriminant of the cubic divided by 16 is `D = -b2^2 b8 - 8 b4^3 - 27 b6^2 + 9 b2 b4 b6`. For the short model `b2 = 0`,
`b4 = 2A`, `b6 = 4B`, `b8 = -A^2`, so `D = -8 (2A)^3 - 27 (4B)^2 = -16 (4 A^3 + 27 B^2)`. The code stores
`sum = 4 A^3 + 27 B^2` in `i128` with `checked_mul` and `checked_add`. `sum = 0` gives `InvalidInput`. The code also checks that
`-16 sum` fits in `i128`, so that `discriminant` cannot overflow. An overflow gives `NoValue`.

## Curve::coefficients
Definition: returns the stored pair `(A, B)` unchanged, as given to `Curve::new`.

Derivation: no calculation. The pair is the data of the short model, so the function is a read of two fields.

## Curve::discriminant
`Delta = -16 (4 A^3 + 27 B^2)`, exact in `i128`.

Derivation: the value `D` of `Curve::new` is the discriminant `Delta` of the model (the usual name). With `b2 = 0`, `b4 = 2A`,
`b6 = 4B` it is `-64 A^3 - 432 B^2 = -16 (4 A^3 + 27 B^2)`. The code multiplies the stored `sum` by `-16`; the factor was
checked in `Curve::new`, so the product does not overflow.

## Curve::j_invariant_fraction
`j = 1728 * 4 A^3 / (4 A^3 + 27 B^2)` as a reduced fraction with a positive denominator.

Derivation: put `c4 = b2^2 - 24 b4`. For the short model `c4 = -48 A`. `j = c4^3 / Delta` with `Delta` of
`Curve::discriminant`. Then `j = (-48 A)^3 / (-16 (4 A^3 + 27 B^2)) = 6912 A^3 / (4 A^3 + 27 B^2)` (`48^3 = 110592 = 16 * 6912`).
A change of variables `x = u^2 x' + r` (and the matching `y`) multiplies `c4` by `u^-4` and `Delta` by `u^-12`, so
`c4^3 / Delta` does not change: `j` depends on the curve and not on the model. The code forms `6912 A^3` with
`checked_mul` (`NoValue` on overflow), divides numerator and denominator by their gcd, and moves the sign to the numerator.
`A = 0` gives numerator 0 and, after the gcd, the fraction `(0, 1)`.

## Curve::j_invariant
The same value as `f64`.

Derivation: the code converts the numerator and the denominator of `j_invariant_fraction` to `f64` and divides them; the
formula and its derivation are those of `Curve::j_invariant_fraction`. One rounding in each conversion and one in the quotient.

## CurveFp::new
Makes the curve over `F_p`, `p` a prime with `5 <= p < 2^62`.

Derivation: the discriminant argument of `Curve::new` uses only ring operations, so it holds in `F_p` for `p > 3`: the cubic
has a double root exactly when `4 A^3 + 27 B^2 = 0 mod p`. The code reduces `A`, `B` modulo `p` (also negative values), then
tests `4 A^3 + 27 B^2 = 0` with `mul_mod` and `add_mod`. A zero gives `InvalidInput` ("bad prime"). `p` outside the range,
or not prime (`is_prime`), gives `InvalidInput`. The bound `2^62` keeps the sum of two residues in `u64`.

## CurveFp::modulus
Definition: returns the prime `p` that `CurveFp::new` stored.

## CurveFp::is_on_curve
Tests `y^2 = x^3 + A x + B mod p` for an affine point; the point at infinity is on the curve.

Derivation: the equation is the model with `a1 = a2 = a3 = 0`. The code compares `y^2 mod p` with `x^3 + A x + B mod p`
(both are in `0..p`), and also requires `x < p` and `y < p`.

## CurveFp::neg
`-(x, y) = (x, -y mod p)`; `-O = O`.

Derivation: a vertical line `x = x0` cuts the curve in the points with `y^2 = f(x0)`, that is `y` and `-y` (the model has no
`x y` and `y` terms), and in the point at infinity. Three points on a line have the sum 0, so `(x0, y) + (x0, -y) + O = O`,
and `-(x0, y) = (x0, -y)`. A point with `y = 0` is its own negative.

## CurveFp::add
Chord rule: three points on a line have the sum 0.

Derivation: let `P1 = (x1, y1)`, `P2 = (x2, y2)`, `x1 != x2`. The line through them has the slope `l = (y2 - y1) / (x2 - x1)`
(the inverse exists in `F_p`, `x2 - x1 != 0 mod p`). Put `y = y1 + l (x - x1)` in `y^2 = x^3 + A x + B`: the result is a
cubic `x^3 - l^2 x^2 + ... = 0` whose three roots are `x1`, `x2`, `x3'`. The sum of the roots is minus the coefficient of `x^2`,
that is `l^2`, so `x3 = l^2 - x1 - x2`. The third point on the line is `(x3, y1 + l (x3 - x1))`. The sum `P1 + P2` is
its reflection (`CurveFp::neg`): `y3 = l (x1 - x3) - y1`. The code does exactly this with `mul_mod`, `sub_mod`, `inv_mod`.
Cases: `O + Q = Q`; `x1 = x2` and `y1 + y2 = 0` is a vertical line, the sum is `O`; `x1 = x2` with `y1 + y2 != 0` means
`P1 = P2` (the equation gives only `y` and `-y` for one `x`), and the code calls `double`. Every step is a rational
expression, so it is valid in `F_p`.

## CurveFp::double
Tangent rule.

Derivation: implicit differentiation of `y^2 = x^3 + A x + B` gives `2 y y' = 3 x^2 + A`, so the tangent at `(x, y)`,
`y != 0`, has the slope `l = (3 x^2 + A) / (2 y)` (`2` is a unit in `F_p`, `p` odd). The tangent meets the cubic in `x` twice and
in a third root, so the sum of the roots gives `x3 = l^2 - 2 x`, and `y3 = l (x - x3) - y` (the reflection). A point with
`y = 0` has a vertical tangent: the double is `O`. `2 O = O`. The formula is rational, so it is valid in `F_p`.

## CurveFp::scalar_mul
`k P` by doubling and adding on the binary digits of `k` (right to left).

Derivation: write `k = sum b_i 2^i`, `b_i` in `{0, 1}`. Then `k P = sum b_i (2^i P)` by the group law. The code keeps
`base = 2^i P` (one `double` for each digit) and adds it to the accumulator when `b_i = 1`. `k = 0` gives `O`. The loop runs
`floor(log2 k) + 1` times.

## CurveFp::point_count_legendre
`#E(F_p) = p + 1 + sum_{x in F_p} (f(x) / p)`, `f(x) = x^3 + A x + B`, `(. / p)` the Legendre symbol.

Derivation: for a fixed `x` the equation `y^2 = f(x)` has `1 + (f(x)/p)` solutions `y` in `F_p` (2 if `f(x)` is a nonzero
square, 1 if `f(x) = 0`, 0 if it is a non-square; the model `(2y)^2 = 4 f(x)` has the same count because 2 is a unit). Add the
point at infinity: `#E = 1 + sum_x (1 + (f(x)/p)) = p + 1 + sum_x (f(x)/p)`. The code sums the symbol over `x = 0..p-1`
in `i64`. Cost: `p` symbols.

## CurveFp::point_count_bsgs
Baby steps and giant steps in the Hasse interval, for large `p`.

Derivation: Hasse's theorem (used, not proved here): `|p + 1 - #E| <= 2 sqrt p`, so `#E` lies in `[p + 1 - 2 sqrt p, p + 1 + 2 sqrt p]`.
The code uses `r = isqrt(p) + 1`, the interval `lo = p + 1 - 2 r` and width `4 r + 1`, which contains it. For a random point `P` of
order `n`, `n` divides `#E` (Lagrange). So `#E` is a number `N` in the interval with `N P = O`. Let `m = isqrt(width)/2 + 1`.
Baby steps: store the `x` coordinates of `P, 2P, ..., mP` (sorted, in the caller's `work`); `-jP` has the same `x` as `jP`.
Giant steps: the points `(base) P` for `base = lo + m, lo + m + (2m + 1), ...` cover the interval with step `2m + 1`.
When `base P = +-jP` for `1 <= j <= m`, then `(base -+ j) P = O`: a candidate. If more than one candidate stays,
take another random point (the order of the point divides each true `#E`, so the false ones fail on some point). The
code also uses the quadratic twist by a non-residue `d`: it has `2p + 2 - #E` points, and its candidates are tested
the same way. When one candidate is left it is `#E`. Failure after the fixed number of tries gives `NoConvergence`.
For `p < 101` the code calls `point_count_legendre`. A `work` shorter than `point_count_work_len(p)` gives `InvalidInput`.

## CurveFp::point_count
Chooses the method: `p <= 4096` uses `point_count_legendre`, a larger `p` uses `point_count_bsgs`. The result is the same number
as that of the two methods; the choice only changes the cost.

## point_count_work_len
The number of `u64` values that `point_count_bsgs` needs: `m = isqrt(4 r + 1)/2 + 1` with `r = isqrt(p) + 1`, the length of the
baby-step table of the derivation of `CurveFp::point_count_bsgs`. It grows like `p^(1/4)`.

## frobenius_trace
`a_p = p + 1 - #E`.

Definition: the Frobenius trace is the difference between `p + 1` and the number of points. The code computes it in `i128`.
By Hasse's theorem (used, not proved) `|a_p| <= 2 sqrt p`; a count that gives a larger `|a_p|` (tested as `a_p^2 > 4 p`) is
refused with `InvalidInput`. `p` must satisfy `2 <= p < 2^62`.

## sato_tate_angle
`theta = arccos(a_p / (2 sqrt p))`, in radians, in `[0, pi]`.

Definition: the angle `theta` with `a_p = 2 sqrt p cos(theta)`. By Hasse's theorem the argument of `arccos` is in `[-1, 1]`;
the code checks `a_p^2 <= 4 p` first and clamps the rounded quotient to `[-1, 1]`.

## euler_factor
`1 / (1 - a_p p^-s + p^(1-2s))` for a prime of good reduction; `1 / (1 - a_p p^-s)` for a prime of bad reduction (`a_p` in `{-1, 0, 1}`).

Definition: the local factor of the L-series at `p`. The code computes `p^-s = exp(-s ln p)` and `p^(1-2s) = exp((1 - 2s) ln p)`.
A zero or non-finite denominator gives `NoValue`; a good prime also needs `|a_p| <= 2 sqrt p` (`InvalidInput`).
