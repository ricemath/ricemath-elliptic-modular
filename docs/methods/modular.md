# Methods: modular.rs

All four q-series functions share one method (design point C8 of PLAN.md). `tau` is dimensionless, `Im tau > 0`.
Steps: `reduce_tau(tau)` gives `tp`, the matrix and `s = c tau + d`; `q = exp(2 pi i tp)` with `|q| < 0.0044`; the
series or the product is summed at `tp`; the value is transformed back with `s`; each result goes through a
finite check (`NoValue` for a non-finite result). The errors of `reduce_tau` pass through.

## eisenstein_e4
`E4 = 1 + 240 sum sigma_3(n) q^n` at `tp`, with `sigma_3(n)` the sum of the cubes of the divisors of `n` (summed in `u32`, exact).
Stop after term `n` when `|q|^n n^4 1024 <= EPSILON`; after 64 terms `NoConvergence`. Result: `E4(tp) / s^4`.

Derivation: lattice `L = Z + Z tau`, `G_2k(tau) = sum_{(m,n) != 0} (m + n tau)^(-2k)` for `k >= 2` (absolutely convergent).
Lipschitz formula: differentiate the partial fractions `pi cot(pi z) = sum_m 1/(z + m)` (symmetric sum) `2k - 1` times, with
`pi cot(pi z) = -pi i (1 + 2 sum_{d>=1} e^(2 pi i d z))` for `Im z > 0`, which gives
`sum_m (m + z)^(-2k) = ((2 pi i)^(2k) / (2k - 1)!) sum_{d>=1} d^(2k-1) e^(2 pi i d z)`.
Split `G_2k` into the terms `n = 0` (`2 zeta(2k)`) and `n != 0` (pairs `+-n`, `z = n tau`): `G_2k = 2 zeta(2k) + 2 ((2 pi i)^(2k)/(2k-1)!) sum_{n>=1} sum_{d>=1} d^(2k-1) q^(n d)`, `q = e^(2 pi i tau)`.
Collect `N = n d`: `sum_{d | N} d^(2k-1) = sigma_(2k-1)(N)`. With `zeta(2k) = (-1)^(k+1) B_2k (2 pi)^(2k) / (2 (2k)!)`
the ratio of the two parts is a rational number: `G_2k = 2 zeta(2k) E_2k`, `E_2k = 1 - (4k / B_2k) sum sigma_(2k-1)(N) q^N`.
The cases of the code: `zeta(4) = pi^4/90`, `zeta(6) = pi^6/945`, so `E4 = 1 + 240 sum sigma_3(N) q^N`, `E6 = 1 - 504 sum sigma_5(N) q^N`.
Weight: the lattice of `tau' = (a tau + b)/(c tau + d)` (`a d - b c = 1`) satisfies `(c tau + d)(Z + Z tau') = Z (c tau + d) + Z (a tau + b) = Z + Z tau`, so
`G_2k(tau') = (c tau + d)^(2k) G_2k(tau)` and `E_2k(tau) = E_2k(tau') / s^(2k)`, `s = c tau + d`: this is the last step of the code (`reduce_tau` gives `tau'`, `s`).
The sum `sigma_3(n)` runs over the divisors of `n`; the stop rule bounds the tail by the geometric series of `|q|^n n^4`.

## eisenstein_e6
`E6 = 1 - 504 sum sigma_5(n) q^n` at `tp`; stop rule with `n^6` in place of `n^4`; 64 terms at most. Result: `E6(tp) / s^6`.

Derivation: as for `eisenstein_e4` with `k = 3`: `zeta(6) = pi^6/945`, `E6 = 1 - 504 sum sigma_5(N) q^N`, weight 6, so `E6(tau) = E6(tau') / s^6`.

## modular_discriminant
`Delta = q prod (1 - q^n)^24` at `tp`. The product `p = prod (1 - q^n)` stops after factor `n` when `|q^n| <= EPSILON / 64`
(64 factors at most, then `NoConvergence`); `p^24` is `p^16 p^8` by squaring. Result: `Delta(tp) / s^12`.
It is not `(E4^3 - E6^2) / 1728`: that form cancels by a factor above 200.

Definition and derivation: the code calculates `Delta(tau) = eta(tau)^24 = q prod (1 - q^n)^24`, without the factor `(2 pi)^12`.
The discriminant of the lattice `Z + Z tau` is `g2^3 - 27 g3^2 = (2 pi)^12 (E4^3 - E6^2) / 1728`, because `g2 = (4/3) pi^4 E4` and
`g3 = (8/27) pi^6 E6` (see below): `g2^3 = (64/27) pi^12 E4^3`, `27 g3^2 = (64/27) pi^12 E6^2`, and `(64/27) = (2^12)/1728`.
The theorem that is used (Jacobi's product, not proved here) is `E4^3 - E6^2 = 1728 q prod (1 - q^n)^24`. So the lattice discriminant is
`(2 pi)^12 eta(tau)^24`; the function of the code is this value divided by `(2 pi)^12`. Weight 12: `E4^3 - E6^2` has weight 12 by the weights of
`E4` and `E6`, so `Delta(tau) = Delta(tau') / s^12`, the last step of the code. The remark above shows why the code does not form
`E4^3 - E6^2`: the two terms nearly cancel.

## klein_j
`j = E4(tp)^3 / Delta(tp)`, with `Delta(tp)` from the product above. `j` is invariant under the modular group, so there is no factor `s`.
`j(i) = 1728`, `j(rho) = 0`.

## weierstrass_g2
`g2 = 4 pi^4 E4(tau) / 3` (lattice with periods 1 and `tau`). Calls `eisenstein_e4`; errors pass through.

Derivation: the Weierstrass invariant of the lattice `Z + Z tau` is `g2 = 60 G4`. With `G4 = 2 zeta(4) E4 = (pi^4/45) E4` (see `eisenstein_e4`): `g2 = (60/45) pi^4 E4 = (4/3) pi^4 E4`, the formula of the code.

## weierstrass_g3
`g3 = 8 pi^6 E6(tau) / 27`. Calls `eisenstein_e6`; errors pass through.

Derivation: `g3 = 140 G6` and `G6 = 2 zeta(6) E6 = (2 pi^6/945) E6` (see `eisenstein_e6`): `g3 = (280/945) pi^6 E6 = (8/27) pi^6 E6`, the formula of the code.

## weierstrass_p
Let `s = c tau + d` and `tp` the reduced point, `q = exp(i pi tp)`, `w = z / s` shifted by lattice periods of `tp`
(`w.im` rounded to a multiple of `Im tp`, then `w.re` rounded to an integer), `v = pi w`.
Then `p(z) = pi^2 [ (theta2(0) theta3(0) theta4(v) / theta1(v))^2 - (theta2(0)^4 + theta3(0)^4) / 3 ] / s^2`.
A lattice point (`theta1(v) = 0` or `z` on the lattice) gives `NoValue`. For `f32` the work is done in `f64` (guard digits).
Range: `z` finite, `tau` as for `reduce_tau`.

## weierstrass_p_prime
Same reduction as `weierstrass_p`. `p'(z) = -2 pi^3 [theta2(0) theta3(0) theta4(0)]^2 theta2(v) theta3(v) theta4(v) / (theta1(v)^3 s^3)`.
Poles give `NoValue`; `f32` is computed in `f64`.

## weierstrass_zeta
`w = z / s`, `e = pi^2 E2(tp) / 3`, `zeta(z) = (e w + pi theta1'(v) / theta1(v)) / s`, `v = pi w`. A lattice point gives `NoValue`.
`f32` is computed in `f64`. The quasi-periodic term uses `eisenstein_e2`.

## weierstrass_sigma
`sigma(z) = s exp(e w^2 / 2) theta1(v) / (pi theta1'(0))` with `w`, `e`, `v` as in `weierstrass_zeta`. On the lattice the result is zero.
