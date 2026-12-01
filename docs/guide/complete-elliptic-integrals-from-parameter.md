# Compute complete elliptic integrals K and E from parameter m

Compute the dimensionless complete elliptic integrals of the first kind K(m) and second kind E(m) with the arithmetic-geometric mean (AGM). Pass the parameter m = k², where k is the modulus.

## Compute and print the result

Run this body in a function returning `Result<(), ricemath_elliptic_modular::Error>`.
It runs as `tests/doc_examples.rs::complete_elliptic_integrals_from_parameter_block_1`.

```rust
esult<(), ricemath_elliptic_modular::Error> {
use ricemath_elliptic_modular::{Error, ellipe, ellipk};
let m = 0.5_f64; // Dimensionless parameter, not modulus.
let k = ellipk(m)?;
let e = ellipe(m)?;
println!("m={m}, K={k}, E={e} (all dimensionless)");
assert!(k.is_finite() && e.is_finite());
assert!(matches!(ellipk(1.0_f64), Err(Error::NoValue { .. })));
assert_eq!(ellipe(1.0_f64)?, 1.0);
Ok(())
```

## Supply inputs in the correct units

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `m` | dimensionless | finite, m ≤ 1 | `InvalidInput`; K(1) gives `NoValue`, E(1) = 1 |

## Handle errors

`InvalidInput` means the parameter needs correction. `NoValue` reports the K(1) pole or a nonfinite result. `NoConvergence` reports failure of the AGM stop rule within 40 steps. Propagate errors with `?`; do not replace a pole with zero.

## Check measured accuracy

[Validation report](../validation-report.json): worst measured error divided by `eps * scale`.
These fixture measurements are not a relative-error guarantee. `eps` is 2⁻⁵² for f64 and 2⁻²³ for f32.
The scale is |reference value| for both integrals.

| Function | f64 worst | f32 worst |
|---|---|---|
| `ellipk` | 8.244e-01 | 1.092e+00 |
| `ellipe` | 1.008e+01 | 1.496e+01 |

## Avoid input and precision pitfalls

Negative m is valid here, but not for the nome or Jacobi functions. Squaring a modulus is required before calling these functions. An f32 input close to 1 can round to 1 and make K return `NoValue`; select f64 before rounding occurs.

## Related

[Specifications: K](../../spec/ellipk.yaml), [E](../../spec/ellipe.yaml). [Error scales (C10)](../../PLAN.md#design-points).
[Convert m to nome q](elliptic-nome-and-parameter.md); [compute real Jacobi functions](real-jacobi-elliptic-functions.md).
