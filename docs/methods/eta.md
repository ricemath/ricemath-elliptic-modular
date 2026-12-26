# Methods: eta.rs

## dedekind_eta
Calculates `eta(tau) = q^(1/24) prod_{n>=1} (1 - q^n)`, `q = exp(2 pi i tau)`, for `Im tau > 0` (`tau` has no unit).

Steps that the code does:
1. `reduce_tau(tau)` gives `tp` in the fundamental domain, the matrix, and the root index `r`; its errors pass through.
2. `q = exp(2 pi i tp)`; here `|q| <= exp(-pi sqrt 3)`, about 0.0043.
3. Product: `p = prod (1 - q^n)`; stop after the factor `n` when `|q^n| <= EPSILON / 64`; after 64 factors `Error::NoConvergence`.
4. `pre = exp(pi i tp / 12)` (this is `q^(1/24)`), `root = exp(i pi r / 12)`.
5. `eta(tau) = pre p / (root sqrt(c tau + d))`, principal square root; a non-finite result gives `Error::NoValue`.

Range and errors: `Re tau`, `Im tau` finite and `Im tau > 0` (else `InvalidInput tau`); `Unsupported` when the reduction matrix is not exact.
Source: the transformation `eta(tau') = root sqrt(c tau + d) eta(tau)` is documented with `reduce_tau`; the product is the definition of eta. No source text was read for it yet.

## eisenstein_e2
Calculates the quasi-modular series `E2(tau) = 1 - 24 sum_{n>=1} n q^n / (1 - q^n)`, `q = exp(2 pi i tau)`.

Steps: reduce `tau` to `tp` with matrix `(a b; c d)`; sum the series at `tp` (at most 64 terms, then `NoConvergence`);
transform back with `E2(tau) = (E2(tp) + 6 i c (c tau + d) / pi) / (c tau + d)^2`.
Range: finite `tau` with `Im tau > 0`; errors of `reduce_tau` pass through; a non-finite result gives `NoValue`.
Source: the transformation law is the spec formula; no source text was read for it yet (see docs/missing-citations.txt).
