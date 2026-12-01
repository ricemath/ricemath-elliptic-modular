# ricemath-elliptic-modular

Elliptic and modular functions in Rust for `f32` and `f64`: the complete elliptic integrals `K(m)` and `E(m)`,
the nome and its inverse, the Jacobi elliptic functions `sn`, `cn`, `dn` of real and complex arguments,
and the amplitude `am` of a real argument, the Jacobi theta functions of a complex argument and a complex nome, and the modular
functions of `tau`: the Dedekind eta function, the Eisenstein series `E4` and `E6`, the modular discriminant and
the Klein j-invariant, with the reduction of `tau` to the fundamental domain. `no_std`, no allocation, no
unsafe code, results bit-identical on every platform (all transcendental math through `libm`).

## Status: release 0.1 ready for the owner

All release 0.1 rows are done. The owner performs the first publish using the
[release checklist](docs/release-checklist-0.1.md). Nothing is on crates.io yet;
the crate keeps `publish = false`.

Every function is checked against mpmath at 60 digits (and a second, independent calculation in mpmath that
must agree), against `scipy.special` where scipy has the function, and by properties (the Legendre relation,
the Jacobi identity, `j(i) = 1728`, the modular transformations).

```rust
use ricemath_elliptic_modular::{ellipe, ellipk, jacobi_sn};

let k = ellipk(0.5_f64).unwrap(); // 1.8540746773013719...
let e = ellipe(0.5_f64).unwrap(); // 1.3506438810476755...
let sn = jacobi_sn(k, 0.5_f64).unwrap();
assert!((sn - 1.0).abs() < 1e-14);
```

Conventions: the parameter `m = k^2`; the theta functions take the nome `q = exp(i pi tau)`; the modular
functions take `tau` in the upper half plane (the conventions of mpmath).

## Functions

Measured maxima from [the validation report](docs/validation-report.json), for route O
against the oracle: errors are in units of each fixture row's `eps * scale`, with
`eps = 2^-52` for f64 and `2^-23` for f32. These are measured fixture errors, not
relative error guarantees; the acceptance bound is the row's factor `k`. Tuple
functions show the largest error among their three components. Summaries and
short ranges follow the [specifications](spec/).

| Function | What it gives (spec summary) | Stated range (short form) | Route O f64 | Route O f32 |
|---|---|---|---:|---:|
| `ellipk` | the complete elliptic integral of the first kind K(m), parameter m = k^2 | finite m <= 1; m = 1: NoValue | 8.244e-01 | 1.092e+00 |
| `ellipe` | the complete elliptic integral of the second kind E(m), parameter m = k^2 | finite m <= 1; E(1) = 1 | 1.008e+01 | 1.496e+01 |
| `nome` | the nome q(m) = exp(-pi K(1 - m) / K(m)) of the parameter m | finite m in [0, 1]; q(0) = 0, q(1) = 1 | 1.784e+00 | 1.551e+00 |
| `parameter_from_nome` | the parameter m of the nome q (the inverse of nome) | finite q in [0, 1]; q >= 0.9 rounds to m = 1 | 7.500e+00 | 7.000e+00 |
| `jacobi_sn_cn_dn` | the Jacobi elliptic functions sn, cn, dn of a real argument u and a parameter m in [0, 1] | finite u, finite m in [0, 1] | 1.814e+04 | 4.410e+01 |
| `jacobi_sn` | the Jacobi elliptic functions sn, cn, dn of a real argument u and a parameter m in [0, 1] | finite u, finite m in [0, 1] | 1.461e+00 | 1.695e+00 |
| `jacobi_cn` | the Jacobi elliptic functions sn, cn, dn of a real argument u and a parameter m in [0, 1] | finite u, finite m in [0, 1] | 1.814e+04 | 4.410e+01 |
| `jacobi_dn` | the Jacobi elliptic functions sn, cn, dn of a real argument u and a parameter m in [0, 1] | finite u, finite m in [0, 1] | 1.620e+04 | 3.120e+01 |
| `jacobi_am` | the Jacobi amplitude am(u \| m), continuous in u (am(u + 2K) = am(u) + pi) | finite u, finite m in [0, 1] | 1.018e+01 | 1.446e+00 |
| `jacobi_sn_cn_dn_complex` | the Jacobi elliptic functions sn, cn, dn of a complex argument z and a real parameter m in [0, 1] | finite z, finite m in [0, 1]; poles: NoValue | 1.017e+00 | 1.592e+00 |
| `jacobi_sn_complex` | the Jacobi elliptic functions sn, cn, dn of a complex argument z and a real parameter m in [0, 1] | finite z, finite m in [0, 1]; poles: NoValue | 1.017e+00 | 1.011e+00 |
| `jacobi_cn_complex` | the Jacobi elliptic functions sn, cn, dn of a complex argument z and a real parameter m in [0, 1] | finite z, finite m in [0, 1]; poles: NoValue | 7.004e-01 | 1.374e+00 |
| `jacobi_dn_complex` | the Jacobi elliptic functions sn, cn, dn of a complex argument z and a real parameter m in [0, 1] | finite z, finite m in [0, 1]; poles: NoValue | 9.587e-01 | 1.592e+00 |
| `theta1` | the Jacobi theta functions theta1 to theta4 of a complex argument z and a complex nome q (\|q\| <= 0.6), the convention of mpmath jtheta | finite z, q; abs(q) <= 0.6; 0.6 < abs(q) < 1: Unsupported; overflow: NoValue | 1.002e+00 | 1.192e+00 |
| `theta2` | the Jacobi theta functions theta1 to theta4 of a complex argument z and a complex nome q (\|q\| <= 0.6), the convention of mpmath jtheta | finite z, q; abs(q) <= 0.6; 0.6 < abs(q) < 1: Unsupported; overflow: NoValue | 9.642e-01 | 2.307e+00 |
| `theta3` | the Jacobi theta functions theta1 to theta4 of a complex argument z and a complex nome q (\|q\| <= 0.6), the convention of mpmath jtheta | finite z, q; abs(q) <= 0.6; 0.6 < abs(q) < 1: Unsupported; overflow: NoValue | 1.075e+00 | 1.188e+00 |
| `theta4` | the Jacobi theta functions theta1 to theta4 of a complex argument z and a complex nome q (\|q\| <= 0.6), the convention of mpmath jtheta | finite z, q; abs(q) <= 0.6; 0.6 < abs(q) < 1: Unsupported; overflow: NoValue | 1.075e+00 | 1.081e+00 |
| `reduce_tau` | the reduction of tau (Im tau > 0) to the fundamental domain of SL(2, Z), with the matrix and the eta root | finite tau, Im tau > 0; Unsupported at matrix limit 2^MANTISSA_DIGITS | 4.063e-01 | 2.228e-01 |
| `dedekind_eta` | the Dedekind eta function of tau in the upper half plane | input rules of reduce_tau | 2.893e+00 | 3.521e+00 |
| `eisenstein_e4` | the normalized Eisenstein series E4 and E6 of tau in the upper half plane | input rules of reduce_tau; overflow: NoValue | 9.888e-01 | 5.880e-01 |
| `eisenstein_e6` | the normalized Eisenstein series E4 and E6 of tau in the upper half plane | input rules of reduce_tau; overflow: NoValue | 5.366e-01 | 2.984e-01 |
| `modular_discriminant` | the modular discriminant Delta = eta^24 and the Klein j-invariant j = E4^3 / Delta (j(i) = 1728) | input rules of reduce_tau; overflow: NoValue | 3.844e+00 | 5.675e+00 |
| `klein_j` | the modular discriminant Delta = eta^24 and the Klein j-invariant j = E4^3 / Delta (j(i) = 1728) | input rules of reduce_tau; overflow: NoValue | 9.481e+00 | 1.778e+00 |

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
