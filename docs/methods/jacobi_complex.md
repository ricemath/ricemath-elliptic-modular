# Methods: jacobi_complex.rs

For `z = x + i y` and `m` in `[0, 1]`. The real functions of `jacobi` are used at `(x | m)` and at `(y | 1 - m)`.
With `(s, c, d)` at `(x | m)` and `(s1, c1, d1)` at `(y | 1 - m)`, `den = c1^2 + m s^2 s1^2`:
`sn = (s d1 + i c d s1 c1) / den`, `cn = (c c1 - i s d s1 d1) / den`, `dn = (d c1 d1 - i m s c s1) / den`.
Errors: `m` not finite or outside `[0, 1]` gives `InvalidInput m`; `z` not finite gives `InvalidInput z`; `den = 0` (a pole) gives `NoValue`.
The formulas are the addition formulas and the imaginary transformation of the Jacobi functions; the spec names them, no source text was read yet.

## jacobi_sn_cn_dn_complex
Returns the three values above in one call (one `den`).

## jacobi_sn_complex
The first of the three values.

## jacobi_cn_complex
The second of the three values.

## jacobi_dn_complex
The third of the three values.
