# Methods: modular.rs

All four q-series functions share one method (design point C8 of PLAN.md). `tau` is dimensionless, `Im tau > 0`.
Steps: `reduce_tau(tau)` gives `tp`, the matrix and `s = c tau + d`; `q = exp(2 pi i tp)` with `|q| < 0.0044`; the
series or the product is summed at `tp`; the value is transformed back with `s`; each result goes through a
finite check (`NoValue` for a non-finite result). The errors of `reduce_tau` pass through.

## eisenstein_e4
`E4 = 1 + 240 sum sigma_3(n) q^n` at `tp`, with `sigma_3(n)` the sum of the cubes of the divisors of `n` (summed in `u32`, exact).
Stop after term `n` when `|q|^n n^4 1024 <= EPSILON`; after 64 terms `NoConvergence`. Result: `E4(tp) / s^4`.

## eisenstein_e6
`E6 = 1 - 504 sum sigma_5(n) q^n` at `tp`; stop rule with `n^6` in place of `n^4`; 64 terms at most. Result: `E6(tp) / s^6`.

## modular_discriminant
`Delta = q prod (1 - q^n)^24` at `tp`. The product `p = prod (1 - q^n)` stops after factor `n` when `|q^n| <= EPSILON / 64`
(64 factors at most, then `NoConvergence`); `p^24` is `p^16 p^8` by squaring. Result: `Delta(tp) / s^12`.
It is not `(E4^3 - E6^2) / 1728`: that form cancels by a factor above 200.

## klein_j
`j = E4(tp)^3 / Delta(tp)`, with `Delta(tp)` from the product above. `j` is invariant under the modular group, so there is no factor `s`.
`j(i) = 1728`, `j(rho) = 0`.

## weierstrass_g2
`g2 = 4 pi^4 E4(tau) / 3` (lattice with periods 1 and `tau`). Calls `eisenstein_e4`; errors pass through.

## weierstrass_g3
`g3 = 8 pi^6 E6(tau) / 27`. Calls `eisenstein_e6`; errors pass through.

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
