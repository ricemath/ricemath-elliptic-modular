# Elliptic curves over prime fields (module `curve`)

Status: implemented in Rust, C, Python (ctypes), C#, Java, R, Go and Ada. Later tasks for other languages read this page for the signatures.
The module is `ricemath_elliptic_modular::curve`. It is `no_std`, allocates nothing (the caller gives
the work memory), and uses `libm` for `f64` functions. It is not constant time: do not use it for
cryptography. No present function changed; every present result is bit for bit the same
(`tests/plain_api_unchanged.rs`).

## Signatures

```rust
pub struct Curve;                     // y^2 = x^3 + A x + B over Q, integer A, B
Curve::new(a: i64, b: i64) -> Result<Curve, Error>
Curve::discriminant(&self) -> i128                    // -16 (4 A^3 + 27 B^2), exact
Curve::coefficients(&self) -> (i64, i64)
Curve::j_invariant_fraction(&self) -> Result<(i128, i128), Error>   // reduced, denominator > 0
Curve::j_invariant(&self) -> Result<f64, Error>

pub enum Point { Infinity, Affine { x: u64, y: u64 } }
pub struct CurveFp;                   // the curve over F_p, 5 <= p < 2^62, p prime
CurveFp::new(a: i64, b: i64, p: u64) -> Result<CurveFp, Error>
CurveFp::modulus(&self) -> u64
CurveFp::is_on_curve(&self, pt: Point) -> bool
CurveFp::neg(&self, pt: Point) -> Point
CurveFp::add(&self, p1: Point, p2: Point) -> Point
CurveFp::double(&self, pt: Point) -> Point
CurveFp::scalar_mul(&self, pt: Point, k: u64) -> Point
CurveFp::point_count(&self, work: &mut [u64]) -> Result<u64, Error>
CurveFp::point_count_legendre(&self) -> u64
CurveFp::point_count_bsgs(&self, work: &mut [u64]) -> Result<u64, Error>
pub fn point_count_work_len(p: u64) -> usize
pub fn is_prime(n: u64) -> bool

pub fn frobenius_trace(p: u64, count: u64) -> Result<i64, Error>
pub fn sato_tate_angle(a_p: i64, p: u64) -> Result<f64, Error>
pub fn euler_factor(a_p: i64, p: u64, good: bool, s: f64) -> Result<f64, Error>
pub fn l_coefficients(ap: &[i64], bad: &[bool], out: &mut [i64]) -> Result<(), Error>
pub struct LValue { pub value: f64, pub tail_bound: f64 }
pub fn l_series(coeffs: &[i64], s: f64) -> Result<LValue, Error>
pub fn l_value_at_1(coeffs: &[i64], conductor: u64, root_number: i32) -> Result<LValue, Error>
```

Index `i` of `ap`, `bad`, `out` and `coeffs` stands for the integer `n = i + 1`.

## Methods

- Count for `p <= 4096`: `p + 1` plus the sum of the Legendre symbols of `x^3 + A x + B`.
- Count for larger `p`: baby steps and giant steps for the order of random points (a fixed seed)
  in `p + 1 - 2 r ..= p + 1 + 2 r`, `r = isqrt(p) + 1`. The table of baby steps is `work`,
  `point_count_work_len(p)` values (about `1.4 p^(1/4)`). When more than one candidate is left,
  further points of the curve are tested, and points of the quadratic twist with the order
  `2 p + 2 - N`. If 200 points do not decide, the call returns `NoConvergence`. Each random point tries at most 1000 values of `x`; when none has a nonzero square right side (possible for a small `p`, on the curve or its twist), the call returns `NoConvergence` instead of looping. For `p < 101` the count is taken directly by the Legendre sum.
- `a_p = p + 1 - count`, and `|a_p| <= 2 sqrt p` is checked.
- `l_coefficients` uses `a(p^(k+1)) = a_p a(p^k) - p a(p^(k-1))` (no second part at a bad prime)
  and `a(m n) = a(m) a(n)` for coprime `m`, `n`.
- `l_value_at_1 = (1 + w) sum a_n / n exp(-2 pi n / sqrt N)`.
- The traces at `p = 2`, `p = 3` and at primes that are bad for the short model only cannot come
  from the short model: the caller gives them.

All these formulas are the equations of the work description; the sources (Silverman 2009,
Cohen 1993, Schoof 1985) were not opened (`read: via` in `spec/curve.yaml`).

## Measured accuracy

Counts and traces are exact whole numbers. The measured values are printed by
`cargo test --release --test curve_accuracy -- --nocapture`.

| Function | Reference | Largest error measured |
|---|---|---|
| `Curve::discriminant`, `j_invariant_fraction` | exact fractions | 0 (exact) |
| `CurveFp::point_count` (both methods) | brute force, 8 curves, all primes 5 <= p < 2000, and p = 4099, 10007, 65537, 1000003 | 0 (exact) |
| `frobenius_trace` | brute force, curves 37a1 and 11a1, p <= 37 | 0 (exact) |
| `sato_tate_angle` | mpmath, 50 digits | 1.1e-16 absolute |
| `euler_factor` | mpmath, 50 digits | 1.2e-16 relative |
| `l_series` (s = 2, 3, 5, M = 120) | mpmath, 50 digits | 1.3e-15 relative |
| `l_value_at_1` (11a1, M = 120) | mpmath, 50 digits; 0.2538418608559107 | 5.6e-17 absolute |
| `l_coefficients` (11a1, M = 120) | the eta product `q prod (1 - q^n)^2 (1 - q^(11 n))^2` | 0 (exact) |

Largest `p` measured: 4611686018427387847 (the largest prime below 2^62). There no second count
exists in the oracle. The test checks that `N P = O` and `(N + 1) P != O` for six independent points
found by the oracle, and the Hasse bound. The count took about 0.8 s in a release build (46341
values of work memory) and the same call twice gives the same count.
The tests checked p = 1000003 and 1000000000039 and 2305843009213693951 in the same way.

## Left out, with the reason

- Schoof's method for larger primes: not built (named in the task as a later possibility).
- `_u` and `_propagate` forms: the integer inputs have no uncertainty. `euler_factor` and `l_series`
  would have a first-order rule in `s` only; no user need is known, so they are not added.
- `_f32` forms: the functions use whole numbers and `f64`; a single-precision sum of `a_n n^-s` would lose
  the accuracy of the bound.
- A bound of the rest of `l_series` for `3/2 < s <= 11/6`: it needs a divisor bound `d(n) <= C n^e`
  with `e < 1/3`; the constant is not known here, so `tail_bound` is infinite there.
- The constant 1.54 in the bound for `s > 11/6` comes from a computer search of `d(n) / n^(1/3)`,
  not from a proof.
- Primes `p = 2`, `p = 3` and primes of bad reduction of the short model: the caller gives `a_p`.
- Languages with these functions now: Rust, C (`capi/`, `double` only, test `capi/tests/curve_exports.rs`), Python (ctypes layer, `python/tests/test_curve.py`; the pyo3 module has no curve functions yet), C#, Java, R (`r/tests/testthat/`), Go (`go/curve.go`), Ada (`ada/src/ricemath_elliptic_modular-curve.ads`), WebAssembly and JavaScript (`wasm/src/lib.rs`, numbers 54 to 72; test `wasm/tests/curve.mjs`) and Excel (`excel/src/functions.ts`; test `excel/tests/curve.test.ts`), all tested against `tests/data/curve.tsv`. Not yet: Perl, MATLAB and Octave, Fortran, COBOL and the Excel XLL (later tasks).

## The C exports (header `capi/include/ricemath_elliptic.h`)

The curve functions work on `y^2 = x^3 + a x + b` with whole-number `a` and `b`. They have a `double` form only; the Rust functions have no `float` form. Every function returns a status code and takes a detail pointer as its last argument, like the other exports. The whole numbers are exact. The curve over `F_p` needs a prime `p` with 5 <= p < 2^62. These functions are not constant time: do not use them for cryptography.

A point is `rm_elliptic_point`: `infinity` is 1 for the point at infinity, else 0, and `x`, `y` are the coordinates. A 128-bit whole number is `rm_elliptic_i128`: the value is `hi * 2^64 + lo`.

| Function | What it gives |
|---|---|
| `rm_elliptic_curve_discriminant(a, b, &out, detail)` | the exact discriminant, as `rm_elliptic_i128` |
| `rm_elliptic_curve_j_invariant(a, b, &out, detail)` | the j-invariant as `double` |
| `rm_elliptic_curve_j_invariant_fraction(a, b, &out, detail)` | the j-invariant as a reduced `rm_elliptic_fraction` |
| `rm_elliptic_curve_is_on_curve(a, b, p, pt, &out, detail)` | 1 when the point is on the curve over `F_p` |
| `rm_elliptic_curve_neg`, `_double` (`a, b, p, pt, &out, detail`) | the negative of a point, twice a point |
| `rm_elliptic_curve_add(a, b, p, p1, p2, &out, detail)` | the sum of two points |
| `rm_elliptic_curve_scalar_mul(a, b, p, pt, k, &out, detail)` | the point `k P` |
| `rm_elliptic_curve_point_count(a, b, p, work, work_len, &out, detail)` | the number of points over `F_p` |
| `rm_elliptic_curve_point_count_legendre(a, b, p, &out, detail)` | the same, by the Legendre sum (small `p`) |
| `rm_elliptic_curve_point_count_bsgs(a, b, p, work, work_len, &out, detail)` | the same, by baby steps and giant steps |
| `rm_elliptic_curve_point_count_work_len(p)` | the number of `uint64_t` values that `work` needs |
| `rm_elliptic_curve_is_prime(n)` | 1 when `n` is prime, else 0 |
| `rm_elliptic_frobenius_trace(p, count, &out, detail)` | `p + 1 - count`, with the Hasse bound checked |
| `rm_elliptic_sato_tate_angle(a_p, p, &out, detail)` | `acos(a_p / (2 sqrt p))` |
| `rm_elliptic_euler_factor(a_p, p, good, s, &out, detail)` | the Euler factor at `s`; `good` is 0 or 1 |
| `rm_elliptic_l_coefficients(ap, bad, n, out, out_len, detail)` | the coefficients `a(1)` to `a(n)`; `bad[i]` is 0 or 1 |
| `rm_elliptic_l_series(coeffs, n, s, &out, detail)` | the sum and a bound of the rest, as `rm_elliptic_l_value` |
| `rm_elliptic_l_value_at_1(coeffs, n, conductor, root_number, &out, detail)` | the value at 1, as `rm_elliptic_l_value` |

The caller gives the work memory of the point count: `work` has `work_len` values, and `rm_elliptic_curve_point_count_work_len(p)` values are enough. An invalid input (for example `p` not prime) gives code 1 with the position of the argument; a null `out` gives code 5. The bound of the rest is infinite when no bound is known. `rm_elliptic_curve_point_count_bsgs` can give `no_convergence` (code 4) for a very small `p`.

The sections of `docs/c-api.md` for these functions (one per function, with an example that the gate runs) are not written yet. Other languages: the C library, Go, Ada, WebAssembly, JavaScript and Excel have these functions now. Perl, MATLAB and Octave, Fortran, COBOL and the Excel XLL do not have them yet; each language page will say so until a later task adds them.
