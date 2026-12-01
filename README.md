# ricemath-elliptic-modular

Elliptic and modular functions in Rust for `f32` and `f64`: the complete elliptic integrals `K(m)` and `E(m)`,
the nome and its inverse, the Jacobi elliptic functions `sn`, `cn`, `dn` and the amplitude `am` of a real and of
a complex argument, the Jacobi theta functions of a complex argument and a complex nome, and the modular
functions of `tau`: the Dedekind eta function, the Eisenstein series `E4` and `E6`, the modular discriminant and
the Klein j-invariant, with the reduction of `tau` to the fundamental domain. `no_std`, no allocation, no
unsafe code, results bit-identical on every platform (all transcendental math through `libm`).

## Status: started, nothing published

The repository is seeded: the float trait, the complex type, the error type, `K(m)`, `E(m)` and the reduction
to the fundamental domain, the oracle fixtures of every planned function and the gate. The SkyBuild factory
writes the other functions row by row (`PLAN.md`). Nothing is on crates.io; the crate has `publish = false`.

Every function is checked against mpmath at 60 digits (and a second, independent calculation in mpmath that
must agree), against `scipy.special` where scipy has the function, and by properties (the Legendre relation,
the Jacobi identity, `j(i) = 1728`, the modular transformations).

```rust
use ricemath_elliptic_modular::{ellipe, ellipk};

let k = ellipk(0.5_f64).unwrap(); // 1.8540746773013719...
let e = ellipe(0.5_f64).unwrap(); // 1.3506438810476755...
```

Conventions: the parameter `m = k^2`; the theta functions take the nome `q = exp(i pi tau)`; the modular
functions take `tau` in the upper half plane (the conventions of mpmath).

## Functions

The release row fills this table (function, stated range, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
