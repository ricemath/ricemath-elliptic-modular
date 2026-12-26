# Methods: complete.rs

Parameter `m = k^2`; `m` finite and at most 1 for the real functions (else `InvalidInput m`). Duplication of the Carlson functions: at most 1000 rounds (then `NoConvergence`).

## ellipk
`K(m) = integral_0^{pi/2} dt / sqrt(1 - m sin^2 t) = pi / (2 agm(1, sqrt(1 - m)))`. `m = 1` gives `NoValue` (K is infinite).
Steps: check `m`; `g = agm(1, sqrt(1 - m))` (error `NoConvergence` when the AGM loop is not done); result `(pi/2) / g`.

## ellipe
`E(m) = K(m) (1 - sum_{n>=0} 2^(n-1) c_n^2)` with the AGM sequence `c_n`, `c_0^2 = m`. `E(1) = 1`.
Steps: `a = 1`, `b = sqrt(1 - m)`, `s = m / 2`, `p = 1/2`; repeat `a1 = (a + b)/2`, `c1 = c^2 / (4 a1)`, `b = sqrt(a b)`, `csq = c1^2`, `p = 2p`, `s = s + p csq`;
stop when `|c1| <= EPSILON a`; result `(pi / (2a)) (1 - s)`; `NoConvergence` when the loop runs out.

## carlson_rf
`RF(x, y, z) = (1/2) integral_0^inf dt / sqrt((t + x)(t + y)(t + z))`. Arguments finite, nonnegative, at most one zero.
Method: the duplication of the arguments (`a -> (a + lambda) / 4` with `lambda` built from the square roots) until the relative spreads
are at most `EPSILON^(1/4) / 4`, then the series of the defining integral to total degree five. Overflow gives `NoValue`.

## carlson_rd
`RD(x, y, z) = (3/2) integral_0^inf dt / ((t + z) sqrt((t + x)(t + y)(t + z)))`; `z > 0`, others as `carlson_rf`. Same duplication, with
the sum of the weighted terms `3 sum 4^-k / (sqrt(a_z) (a_z + lambda))` added to the series tail.

## carlson_rc
`RC(x, y) = RF(x, y, y)` with `x >= 0`, `y != 0`; for `y < 0` the Cauchy principal value.

## ellipf
`F(phi | m) = s RF(c^2, 1 - m s^2, 1) + 2 j K(m)` with `s = sin phi`, `c = cos phi`, `j` the number of half periods removed from `phi`. `phi` finite, `m <= 1`; at `m = 1` crossing `pi/2` gives `NoValue`.

## ellipe_incomplete
`E(phi | m) = s RF - m s^3 RD / 3 + 2 j E(m)` with the arguments of `ellipf`.

## carlson_rj
`RJ(x, y, z, p) = (3/2) integral_0^inf dt / ((t + p) sqrt((t + x)(t + y)(t + z)))`; `x, y, z >= 0`, at most one zero, `p > 0`; duplication as above, degree-five series.

## carlson_rg
`2 RG(x, y, z) = z RF - (x - z)(y - z) RD / 3 + sqrt(x y / z)`; two zeros give `sqrt(z) / 2`.

## ellippi
`Pi(n | m) = RF(0, 1 - m, 1) + n RJ(0, 1 - m, 1, 1 - n) / 3`, `n < 1`, `m < 1`.

## ellippi_incomplete
`Pi(n; phi | m) = s RF(c^2, y, 1) + n s^3 RJ(c^2, y, 1, 1 - n s^2) / 3 + 2 j Pi(n | m)`, `y = 1 - m s^2`; `n < 1`, `phi` finite, `m <= 1`.

The formulas of this page are the ones of the spec files (`spec/ellipk.yaml`, `spec/incomplete.yaml`, `spec/third_kind.yaml`); no source text was read for them yet.
