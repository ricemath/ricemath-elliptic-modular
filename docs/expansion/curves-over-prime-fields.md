# Elliptic curves over prime fields (module `curve`)

Status: implemented in Rust, Go and Ada. Later tasks for other languages read this page for the signatures.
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
  `2 p + 2 - N`. If 200 points do not decide, the call returns `NoConvergence`.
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
- Languages: Go (`go/curve.go`) and Ada (`ada/src/ricemath_elliptic_modular-curve.ads`) have all the functions, tested against `tests/data/curve.tsv`. Not yet: WebAssembly, JavaScript and Excel (the wrapper passes `f64` and calls the C API, which has no curve functions), `capi/` and the other folders: later tasks.
