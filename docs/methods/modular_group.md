# Methods: modular_group.rs

## Reduced::automorphy_factor
Calculates `c tau + d` for the matrix of a `Reduced` value, with `c` and `d` converted exactly to the float type
(`re = fma(c, Re tau, d)`, `im = c Im tau`). It is the factor of the modular transformations. No error.

## reduce_tau
Maps `tau` (`Im tau > 0`) to `tau' = (a tau + b) / (c tau + d)` with `a d - b c = 1` in the fundamental domain
(`|Re tau'| <= 1/2`, `|tau'| >= 1`), and tracks the index `r` (0 to 23) of the 24th root of unity in
`eta(tau') = exp(i pi r / 12) sqrt(c tau + d) eta(tau)`.

Steps that the code does: check that both parts are finite and `Im tau > 0` (else `InvalidInput tau`); start with the
identity matrix; repeat at most 1000 times: round `Re` of the current point to the nearest integer `n`, subtract `n`
times the second row from the first (translation), update `r`, and stop with `Unsupported tau` when a matrix entry
reaches `2^MANTISSA_DIGITS`; when `|t|^2` is below `1 - 8 EPSILON`, apply the inversion `tau -> -1 / tau`; else stop (no stop after 1000 rounds: `NoConvergence`). At the end the matrix is
signed so that `c > 0` (or `c = 0`, `d = 1`), and `r` is rebuilt from the phases that the inversions and translations added, modulo 24.
Source: the generators `T` and `S` of `SL(2, Z)` and the eta transformation are standard facts; no source text was read yet.
