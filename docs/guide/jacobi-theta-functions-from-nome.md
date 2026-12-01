# Compute Jacobi theta functions from a complex nome

Compute the dimensionless Jacobi theta functions θ₁, θ₂, θ₃, and θ₄ from a complex angle z in radians and a complex nome q = exp(iπ tau). The implementation sums theta series after reducing z by their periods and quasi-periods.

## Compute and print the result

Run this body in a function returning `Result<(), ricemath_elliptic_modular::Error>`.
It runs as `tests/doc_examples.rs::jacobi_theta_functions_from_nome_block_1`.

```rust
use ricemath_elliptic_modular::{Complex, Error, theta1, theta2, theta3, theta4};
let z = Complex::new(0.5_f64, 0.0); // Radians.
let q = Complex::new(0.3_f64, 0.0); // Dimensionless nome.
let values = [theta1(z, q)?, theta2(z, q)?, theta3(z, q)?, theta4(z, q)?];
println!("theta1 through theta4 = {values:?} (dimensionless)");
assert!(values.iter().all(|value| value.is_finite()));
assert_eq!(theta3(z, Complex::zero())?, Complex::one());
assert!(matches!(
    theta3(z, Complex::new(0.9, 0.0)),
    Err(Error::Unsupported { .. })
));
Ok(())
```

## Supply inputs in the correct units

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `z.re`, `z.im` | rad | both finite | `InvalidInput` named z |
| complex `q` | dimensionless | finite, abs(q) ≤ `THETA_Q_MAX` = 0.6 | `Unsupported` for 0.6 < abs(q) < 1; `InvalidInput` for abs(q) ≥ 1 or nonfinite |

## Handle errors

`InvalidInput` requires corrected q or z. `Unsupported` means this release cannot evaluate that nome; do not clamp q. `NoValue` reports a result above the type range. `NoConvergence` reports the series limit. The example uses `?` and explicitly checks an unsupported nome.

## Check measured accuracy

[Validation report](../validation-report.json): worst measured error divided by `eps * scale`. These fixture measurements are not a relative-error guarantee. `eps` is 2⁻⁵² for f64 and 2⁻²³ for f32.
The scale is |reference value| + |z| |∂f/∂z| + |ln q| |∂f/∂ln q|. It accounts for sensitivity to both inputs.

| Function | f64 worst | f32 worst |
|---|---|---|
| `theta1` | 1.002e+00 | 1.192e+00 |
| `theta2` | 9.642e-01 | 2.307e+00 |
| `theta3` | 1.075e+00 | 1.188e+00 |
| `theta4` | 1.075e+00 | 1.081e+00 |

## Avoid input and precision pitfalls

Theta uses exp(iπ tau), not the modular-series nome exp(2πi tau). θ₁ and θ₂ use the principal q^(1/4); negative and complex q are accepted. At q = 0 the values are 0, 0, 1, 1. Large imaginary z can overflow f32 even when f64 can represent the result. No modular transformation extends the nome range in this release.

## Related

[Specification](../../spec/theta.yaml). [Error scales (C10)](../../PLAN.md#design-points).
[Convert a real m to q](elliptic-nome-and-parameter.md); [compute complex Jacobi functions](complex-jacobi-elliptic-functions.md).
