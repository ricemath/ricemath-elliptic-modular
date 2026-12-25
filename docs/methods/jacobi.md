# Methods: jacobi.rs

Real argument `u` and parameter `m = k^2`. The units of `u` and `m` are dimensionless.

Common method (descending Landen transformation, the AGM method), used by `jacobi_sn_cn_dn`, `jacobi_sn`, `jacobi_cn`, `jacobi_dn`, `jacobi_am`:
`m` must be finite in `[0, 1]` (`InvalidInput m`, checked first) and `u` finite (`InvalidInput u`).
For `m = 1`: `sn = tanh u`, `cn = dn = 1 / cosh u`, `am = atan(sinh u)`.
Else with `m1 = 1 - m`: `a0 = 1`, `c0 = sqrt m`, `b = sqrt m1`; repeat `n = n + 1`, `a_n = (a_{n-1} + b) / 2`, `c_n = c_{n-1}^2 / (4 a_n)`,
`b = sqrt(a_{n-1} b)` while `|c_n| > EPSILON a_n` (at most 30 steps, then `NoConvergence`). Then `phi = 2^n a_n u` and, for `j = n` down to 1,
`phi = (phi + asin(c_j sin(phi) / a_j)) / 2`. Results: `am = phi`, `sn = sin phi`, `cn = cos phi`, `dn = sqrt(m1 + m cn^2)`.

## jacobi_sn_cn_dn
Returns `(sn, cn, dn)` of the common method in one call.

## jacobi_sn
`sn(u | m) = sin(am)`, from the common method.

## jacobi_cn
`cn(u | m) = cos(am)`, from the common method.

## jacobi_dn
`dn(u | m) = sqrt(1 - m sn^2)`, evaluated as `sqrt(m1 + m cn^2)` to avoid cancellation near `m = 1`.

## jacobi_am
`am(u | m) = phi` with `F(phi | m) = u`; for `m = 1` it is `atan(sinh u)`. The value `phi` of the common method.

## jacobi_sn_cn_dn_any_m
`m` and `u` finite (else `InvalidInput`). For `0 <= m <= 1` the call is `jacobi_sn_cn_dn`.
For `m > 1`, with `r = sqrt m`: `(s, c, d) = jacobi_sn_cn_dn(r u | 1/m)`, result `(s / r, d, c)` (reciprocal modulus).
For `m < 0`, with `n = 1 - m`, `r = sqrt n`: `(s, c, d) = jacobi_sn_cn_dn(r u | -m / n)`, result `(s / (d r), c / d, 1 / d)` (imaginary modulus).
Accuracy is lost when `-m / (1 - m)` rounds to 1.

## jacobi_sn_any_m
The first value of `jacobi_sn_cn_dn_any_m`.

## jacobi_cn_any_m
The second value of `jacobi_sn_cn_dn_any_m`.

## jacobi_dn_any_m
The third value of `jacobi_sn_cn_dn_any_m`.

## jacobi_arcsn
`arcsn(x | m) = F(asin x | m)`, with `F` the incomplete integral of the first kind `ellipf` (Carlson form). `x` in `[-1, 1]`, `m` in `[0, 1]`; else `InvalidInput`.

## jacobi_arccn
`arccn(x | m) = F(atan2(sqrt((1 - x)(1 + x)), x) | m)`. `x` in `[-1, 1]`, `m` in `[0, 1]`.

## jacobi_arcdn
`arcdn(x | m) = F(asin(min(1, sqrt((1 - x)(1 + x) / m))) | m)`. Needs `m > 0` and `x` in `[sqrt(1 - m), 1]`; else `InvalidInput`.

## jacobi_epsilon
`epsilon(u | m) = E(am(u | m) | m)`: `jacobi_am` followed by `ellipe_incomplete`.

## jacobi_zeta
`Z(u | m) = epsilon(u | m) - u E(m) / K(m)`; for `m = 1` it is `epsilon` (the ratio `E/K` is not used). Uses `ellipe` and `ellipk`.
