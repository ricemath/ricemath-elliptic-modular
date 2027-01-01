# Math::RiceMath::EllipticModular

This module calculates elliptic functions and modular functions in pure Perl.
It covers complete and incomplete elliptic integrals, Jacobi functions, the nome,
theta functions, the eta function, Eisenstein series, the Klein j invariant and
Weierstrass functions.
It also provides exact curve invariants, prime field arithmetic, point counts,
Frobenius traces and real L-series sums. It needs no module outside the Perl core.
Integer products use core Math::BigInt when required for exactness.

## Install

    cpanm Math::RiceMath::EllipticModular@0.1.2

## Example

    use Math::RiceMath::EllipticModular qw(ellipk);
    printf "%.15f\n", ellipk(0.5);

## Documentation

Read the guide at
<https://github.com/ricemath/ricemath-elliptic-modular/blob/HEAD/docs/perl.md>.

## Licence

MIT or Apache-2.0, at your choice. See the file LICENSE.

## Curve and L-series functions

Points are `[$x, $y]`; `undef` is infinity. Coefficient arrays start at a(1).
L-series results are hash references with `value` and `tail_bound`. Import names
from `Math::RiceMath::EllipticModular`; the POD documents domains and errors.

| Function and arguments | Result and method |
| --- | --- |
| `curve_discriminant($a, $b)` | Exact discriminant -16 (4 a^3 + 27 b^2), returned as a Math::BigInt. |
| `curve_j_invariant($a, $b)` | The j-invariant as a double. |
| `curve_j_invariant_fraction($a, $b)` | A list (numerator, denominator) of Math::BigInt values, reduced with positive denominator. |
| `curve_is_prime($n)` | True exactly for primes in the unsigned 64-bit range; Miller and Rabin with twelve fixed witnesses. |
| `curve_is_on_curve($a, $b, $p, $point)` | True for a reduced affine point on the curve, or infinity. |
| `curve_neg($a, $b, $p, $point)` | The negative of the point. |
| `curve_add($a, $b, $p, $left, $right)` | The sum of two points, by the chord and tangent formulas. |
| `curve_double($a, $b, $p, $point)` | Twice the point. |
| `curve_scalar_mul($a, $b, $p, $point, $k)` | The point k P for an unsigned 64-bit scalar. |
| `curve_point_count($a, $b, $p)` | The number of points including infinity: Legendre sum through p = 4096, baby and giant steps above it. |
| `curve_point_count_legendre($a, $b, $p)` | The number of points from the Legendre symbol sum; linear in p times the exponentiation cost. |
| `curve_point_count_bsgs($a, $b, $p)` | The number of points by baby and giant steps in the Hasse interval, filtered with the quadratic twist. Below p = 101 it uses the Legendre sum. |
| `curve_point_count_work_len($p)` | The C-compatible number of scratch values, floor(sqrt(4 (floor(sqrt(p)) + 1) + 1) / 2) + 1. Perl count functions allocate their own arrays. |
| `frobenius_trace($p, $count)` | The trace p + 1 - count, checked against the Hasse bound. |
| `sato_tate_angle($a_p, $p)` | The angle acos(a_p / (2 sqrt(p))) in radians. |
| `euler_factor($a_p, $p, $good, $s)` | The reciprocal of 1 - a_p p^(-s) + p^(1 - 2s); the last term is omitted when good is 0. |
| `l_coefficients($ap, $bad)` | An array reference of a(1) through a(M), from equal-length trace and bad-prime array references. Index p - 1 holds a_p and the flag 0 or 1. Composite entries are ignored. Supply traces at 2, 3 and all bad primes. |
| `l_series($coeffs, $s)` | A hash reference with value and tail_bound for the finite sum of a_n n^(-s), s > 3/2. The tail is infinite through s = 11/6. Above it, the bound follows the existing unproved divisor estimate 1.54 n^(1/3). |
| `l_value_at_1($coeffs, $conductor, $root_number)` | A hash reference with value and tail_bound for the exponentially weighted sum at 1; 1 <= conductor <= 2^53, root_number is 1 or -1. The tail follows the existing coefficient estimate; root -1 gives zero. |
| `reduce_max_steps()` | The iteration limit used by reduce_tau, currently 1000. |
