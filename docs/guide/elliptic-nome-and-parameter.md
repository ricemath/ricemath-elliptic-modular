# Convert between elliptic nome q and parameter m

Convert the dimensionless elliptic parameter m = k² to the real nome q, or recover m from q. The nome is q = exp(-π K(1-m)/K(m)), with endpoint limits; the inverse uses theta-null sums.

## Compute and print the result

Run this body in a function returning `Result<(), ricemath_elliptic_modular::Error>`.
It runs as `tests/doc_examples.rs::elliptic_nome_and_parameter_block_1`.

```rust
use ricemath_elliptic_modular::{nome, parameter_from_nome};
let m = 0.5_f64; // Dimensionless parameter.
let q = nome(m)?;
let recovered_m = parameter_from_nome(q)?;
println!("m={m}, q={q}, recovered m={recovered_m} (dimensionless)");
assert!(q > 0.0 && q < 1.0);
assert_eq!(nome(0.0_f64)?, 0.0);
assert_eq!(parameter_from_nome(1.0_f64)?, 1.0);
Ok(())
```

## Supply inputs in the correct units

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `m` for `nome` | dimensionless | finite, [0, 1] | `InvalidInput` |
| `q` for `parameter_from_nome` | dimensionless | finite, [0, 1] | `InvalidInput` |

## Handle errors

Correct `InvalidInput` by checking the named input and its range. `NoConvergence` means an AGM or theta-null sum did not meet its stop rule. `NoValue` reports a nonfinite computed result. The example propagates errors with `?`.

## Check measured accuracy

[Validation report](../validation-report.json): worst measured error divided by `eps * scale`. These fixture measurements are not a relative-error guarantee. `eps` is 2⁻⁵² for f64 and 2⁻²³ for f32.
The scale is |reference value| for each function.

| Function | f64 worst | f32 worst |
|---|---|---|
| `nome` | 1.784e+00 | 1.551e+00 |
| `parameter_from_nome` | 7.500e+00 | 7.000e+00 |

## Avoid input and precision pitfalls

Both endpoints are accepted: q(0) = 0 and q(1) = 1. For q ≥ 0.9 the inverse returns m = 1 in both f32 and f64; a round trip cannot preserve q there. Tiny inputs may underflow sooner in f32. The real nome accepted here has a wider range than the theta API.

## Related

[Specifications: nome](../../spec/nome.yaml), [inverse](../../spec/parameter_from_nome.yaml). [Error scales (C10)](../../PLAN.md#design-points).
[Compute K and E](complete-elliptic-integrals-from-parameter.md); [use a theta nome](jacobi-theta-functions-from-nome.md).
