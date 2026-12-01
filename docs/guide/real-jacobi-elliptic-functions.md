# Compute real Jacobi sn, cn, dn and amplitude

Compute the dimensionless Jacobi elliptic sine sn, cosine cn, and delta amplitude dn of a real elliptic argument u with the descending Landen (AGM) method. `jacobi_am` returns the continuous amplitude in radians.

## Compute and print the result

Run this body in a function returning `Result<(), ricemath_elliptic_modular::Error>`.
It runs as `tests/doc_examples.rs::real_jacobi_elliptic_functions_block_1`.

```rust
use ricemath_elliptic_modular::{jacobi_am, jacobi_sn_cn_dn};
let u = 1.0_f64; // Dimensionless elliptic argument, not degrees.
let m = 0.5_f64; // Dimensionless parameter m = k².
let (sn, cn, dn) = jacobi_sn_cn_dn(u, m)?;
let amplitude = jacobi_am(u, m)?;
println!("sn={sn}, cn={cn}, dn={dn} (dimensionless); am={amplitude} rad");
assert!(sn.is_finite() && cn.is_finite() && dn.is_finite());
assert_eq!(jacobi_sn_cn_dn(0.0_f64, m)?, (0.0, 1.0, 1.0));
Ok(())
```

## Supply inputs in the correct units

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `u` | dimensionless elliptic argument | finite real | `InvalidInput` |
| `m` | dimensionless | finite, [0, 1] | `InvalidInput` |

## Handle errors

`InvalidInput` identifies m or u; m is checked first. Correct the input rather than clamp it silently. `NoConvergence` reports the Landen iteration limit. Use `?` to let the caller handle these errors.

## Check measured accuracy

[Validation report](../validation-report.json): worst measured error divided by `eps * scale`.
These fixture measurements are not a relative-error guarantee. `eps` is 2⁻⁵² for f64 and 2⁻²³ for f32.
The scale includes |reference value| + |u| |derivative|; amplitude also has a scale floor. See design point C10 for the exact rules.

| Function | f64 worst | f32 worst |
|---|---|---|
| `jacobi_sn` | 1.461e+00 | 1.695e+00 |
| `jacobi_cn` | 1.814e+04 | 4.410e+01 |
| `jacobi_dn` | 1.620e+04 | 3.120e+01 |
| `jacobi_am` | 1.018e+01 | 1.446e+00 |

## Avoid input and precision pitfalls

At m = 0 the functions reduce to sin(u), cos(u), 1, and am = u. At m = 1 they use tanh, sech, and atan(sinh u). Large |u| magnifies phase rounding. Near m = 1 and odd multiples of K, cn and dn need larger error bounds. f32 can round m to 1 sooner. Amplitude is continuous, not a principal inverse sine.

## Related

[Specifications: sn, cn, dn](../../spec/jacobi.yaml), [amplitude](../../spec/jacobi_am.yaml). [Error scales (C10)](../../PLAN.md#design-points).
`jacobi_sn`, `jacobi_cn`, and `jacobi_dn` select individual values. See [complex arguments](complex-jacobi-elliptic-functions.md) and [K and E](complete-elliptic-integrals-from-parameter.md).
