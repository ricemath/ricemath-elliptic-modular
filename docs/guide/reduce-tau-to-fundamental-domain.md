# Reduce tau to the modular fundamental domain

Reduce the dimensionless complex period ratio tau to the fundamental domain of the modular group SL(2, Z), and obtain its integer matrix and Dedekind eta root of unity. The method shifts the real part and inverts the point until it reaches the domain.

## Compute and print the result

Run this body in a function returning `Result<(), ricemath_elliptic_modular::Error>`.
It runs as `tests/doc_examples.rs::reduce_tau_to_fundamental_domain_block_1`.

```rust
use ricemath_elliptic_modular::{Complex, Error, reduce_tau};
let tau = Complex::new(0.0_f64, 0.5); // Dimensionless period ratio.
let reduced = reduce_tau(tau)?;
let factor = reduced.automorphy_factor(tau); // Use the original tau.
println!("reduced tau={:?}, c*tau+d={factor:?}", reduced.tau);
println!(
    "matrix={:?}, eta root index={}",
    (reduced.a, reduced.b, reduced.c, reduced.d),
    reduced.eta_root
);
assert_eq!(reduced.tau, Complex::new(0.0, 2.0));
assert_eq!(reduced.a * reduced.d - reduced.b * reduced.c, 1);
assert_eq!(factor, tau);
assert_eq!(reduced.eta_root, 21);
assert!(matches!(
    reduce_tau(Complex::new(0.0_f64, 0.0)),
    Err(Error::InvalidInput { name: "tau", .. })
));
Ok(())
```

## Supply inputs in the correct units

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `tau.re` | dimensionless | finite real | `InvalidInput` named tau |
| `tau.im` | dimensionless | finite, greater than 0 | `InvalidInput` named tau |

The returned point is tau′ = (a tau + b) / (c tau + d), with ad − bc = 1.
It satisfies |Re tau′| ≤ 1/2 and |tau′| ≥ 1 within rounding of the chosen type.
The matrix sign is chosen so c > 0, or c = 0 and d = 1.
The index r = `eta_root` is in 0 through 23 and specifies exp(iπr/12).
It gives eta(tau′) = exp(iπr/12) sqrt(c tau + d) eta(tau), using the principal square root.

## Handle errors

`InvalidInput` requires finite parts and a positive imaginary part.
`Unsupported` means a matrix entry reaches 2²⁴ for f32 or 2⁵³ for f64 and cannot be kept exact in that type.
`NoConvergence` reports failure to finish within 1000 steps.
`NoValue` reports a nonfinite reduced point or result. Propagate errors with `?`.

## Check measured accuracy

[Validation report](../validation-report.json): worst measured error divided by `eps * scale`. These fixture measurements are not a relative-error guarantee. `eps` is 2⁻⁵² for f64 and 2⁻²³ for f32.
For the reduced point, scale = max(1, |reference tau′|). The fixture tests also require the matrix and eta-root index to match exactly.

| Function | f64 worst | f32 worst |
|---|---|---|
| `reduce_tau` | 4.063e-01 | 2.228e-01 |

## Avoid input and precision pitfalls

Pass tau itself, rather than a nome. Prefer f64 for large real shifts or points close to the real axis.
Call `automorphy_factor` with the original tau; that method does not validate its input or check overflow.
If you only need an eta or modular function value, call that function directly: it performs reduction internally and transforms the value back.

## Related

[Specification](../../spec/reduce_tau.yaml). [Reduction rule (C8) and error scales (C10)](../../PLAN.md#design-points).
[Compute modular functions from tau](modular-functions-from-tau.md); [choose a function](index.md#which-function-do-i-need).
