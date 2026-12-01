# Compute complex Jacobi sn, cn and dn

Compute dimensionless complex Jacobi elliptic sn, cn, and dn for z = x + iy and a real parameter m = k². Jacobi addition formulas combine real evaluations at x with parameter m and y with parameter 1-m.

## Compute and print the result

Run this body in a function returning `Result<(), ricemath_elliptic_modular::Error>`.
It runs as `tests/doc_examples.rs::complex_jacobi_elliptic_functions_block_1`.

```rust
use ricemath_elliptic_modular::{jacobi_sn_cn_dn_complex, Complex};
let z = Complex::new(1.0_f64, 0.5); // Both parts dimensionless.
let m = 0.5_f64; // Real, dimensionless parameter.
let (sn, cn, dn) = jacobi_sn_cn_dn_complex(z, m)?;
println!("sn={sn:?}, cn={cn:?}, dn={dn:?} (dimensionless)");
assert!(sn.is_finite() && cn.is_finite() && dn.is_finite());
let origin = jacobi_sn_cn_dn_complex(Complex::new(0.0_f64, 0.0), m)?;
assert_eq!(origin, (Complex::zero(), Complex::one(), Complex::one()));
Ok(())
```

## Supply inputs in the correct units

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `z.re`, `z.im` | dimensionless elliptic argument | both finite | `InvalidInput` named z |
| `m` | dimensionless, real | finite, [0, 1] | `InvalidInput` named m |

## Handle errors

`InvalidInput` checks m before z. `NoValue` means the addition denominator is zero (a pole), or a component is nonfinite. `NoConvergence` propagates a real Landen iteration failure. Propagate with `?`; a pole needs a different evaluation point, not a substituted zero.

## Check measured accuracy

[Validation report](../validation-report.json): worst measured error divided by `eps * scale`.
These fixture measurements are not a relative-error guarantee. `eps` is 2⁻⁵² for f64 and 2⁻²³ for f32.
The scale includes |reference value| + |z| |complex derivative|, so these measurements are sensitive to the evaluation point.

| Function | f64 worst | f32 worst |
|---|---|---|
| `jacobi_sn_complex` | 1.017e+00 | 1.011e+00 |
| `jacobi_cn_complex` | 7.004e-01 | 1.374e+00 |
| `jacobi_dn_complex` | 9.587e-01 | 1.592e+00 |

## Avoid input and precision pitfalls

Near i K(1-m), values can be large and sensitive to rounding. A rounded input near a pole need not produce `NoValue`; it can return a large finite result. Use f64 when f32 input precision is insufficient. The argument z is not a theta angle in radians, and m remains real.

## Related

[Specification](../../spec/jacobi_complex.yaml). [Error scales (C10)](../../PLAN.md#design-points).
`jacobi_sn_complex`, `jacobi_cn_complex`, and `jacobi_dn_complex` select individual values. See [real Jacobi functions](real-jacobi-elliptic-functions.md) and [theta functions](jacobi-theta-functions-from-nome.md).
