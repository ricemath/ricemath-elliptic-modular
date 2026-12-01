# Compute Dedekind eta, Eisenstein series, discriminant and Klein j

Compute the dimensionless Dedekind eta function η, normalized Eisenstein series E4 and E6, modular discriminant Δ, and Klein j-invariant from the complex period ratio tau. The methods evaluate q-series and products after reduction to the modular fundamental domain, then transform the results back.

## Compute and print the result

Run this body in a function returning `Result<(), ricemath_elliptic_modular::Error>`.
It runs as `tests/doc_examples.rs::modular_functions_from_tau_block_1`.

```rust
use ricemath_elliptic_modular::{
    Complex, Error, dedekind_eta, eisenstein_e4, eisenstein_e6, klein_j, modular_discriminant,
};
let tau = Complex::new(0.0_f64, 1.0); // Dimensionless period ratio i.
let eta = dedekind_eta(tau)?;
let e4 = eisenstein_e4(tau)?;
let e6 = eisenstein_e6(tau)?;
let delta = modular_discriminant(tau)?;
let j = klein_j(tau)?;
println!("eta={eta:?}, E4={e4:?}, E6={e6:?}, Delta={delta:?}, j={j:?}");
assert!(
    [eta, e4, e6, delta, j]
        .iter()
        .all(|value| value.is_finite())
);
assert!((j - Complex::from_real(1728.0)).abs() <= 64.0 * f64::EPSILON * 1728.0);
assert!(e6.abs() <= 64.0 * f64::EPSILON);
assert!(matches!(
    klein_j(Complex::new(0.0_f32, 40.0)),
    Err(Error::NoValue { .. })
));
Ok(())
```

## Supply inputs in the correct units

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `tau.re` | dimensionless | finite real | `InvalidInput` named tau |
| `tau.im` | dimensionless | finite, greater than 0 | `InvalidInput` named tau |

Pass tau to every function. Internally the series nome is q = exp(2πi tau).
The normalizations are E4 = 1 + 240 Σ σ₃(n) qⁿ and E6 = 1 − 504 Σ σ₅(n) qⁿ, where σₖ(n) sums the kth powers of the positive divisors of n.
The discriminant is Δ = η²⁴ and j = E4³/Δ, so j(i) = 1728.

## Handle errors

All functions propagate reduction errors: `InvalidInput` for the tau domain, `Unsupported` when a matrix entry reaches 2²⁴ for f32 or 2⁵³ for f64, and `NoConvergence` after 1000 reduction steps.
`NoConvergence` can also report a series or product that misses its stop rule within 64 terms or factors.
`NoValue` reports a nonfinite reduced point or result, including overflow. The example shows the f32 overflow at Im tau = 40 for j.
Propagate errors with `?` and choose the type before constructing tau.

## Check measured accuracy

[Validation report](../validation-report.json): worst measured error divided by `eps * scale`. These fixture measurements are not a relative-error guarantee. `eps` is 2⁻⁵² for f64 and 2⁻²³ for f32.
The scale is |reference value| + |tau| |derivative with respect to tau|. Fixture bounds use an absolute scale near a zero of E4, E6 or j, as specified in design point C10.

| Function | f64 worst | f32 worst |
|---|---|---|
| `dedekind_eta` | 2.893e+00 | 3.521e+00 |
| `eisenstein_e4` | 9.888e-01 | 5.880e-01 |
| `eisenstein_e6` | 5.366e-01 | 2.984e-01 |
| `modular_discriminant` | 3.844e+00 | 5.675e+00 |
| `klein_j` | 9.481e+00 | 1.778e+00 |

## Avoid input and precision pitfalls

The theta nome exp(iπ tau) differs from the modular-series nome exp(2πi tau).
This j is the Klein invariant with j(i) = 1728; it is not j/1728.
Use `modular_discriminant` directly for Δ. It uses a product to avoid cancellation in (E4³ − E6²)/1728.
Near a cusp, eta can underflow to zero. Prefer f64 for large shifts or points close to the real axis.
E4, E6 and Δ have weights 4, 6 and 12; only j is invariant under the modular group. Eta also carries a root of unity and a principal square root factor.

## Related

[Specifications: eta](../../spec/dedekind_eta.yaml), [Eisenstein series](../../spec/eisenstein.yaml), [discriminant and j](../../spec/klein_j.yaml). [Error scales (C10)](../../PLAN.md#design-points).
[Inspect tau reduction and the eta root](reduce-tau-to-fundamental-domain.md); [compute theta functions](jacobi-theta-functions-from-nome.md); [choose a function](index.md#which-function-do-i-need).
