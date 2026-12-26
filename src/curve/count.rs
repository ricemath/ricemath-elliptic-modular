//! Point counts: the Legendre sum for small `p`, baby steps and giant steps for large `p`.

use super::arith::{isqrt, legendre, mul_mod, sqrt_mod};
use super::fp::{CurveFp, Point};
use crate::error::Error;

/// The largest `p` for which `point_count` sums Legendre symbols.
const LEGENDRE_MAX: u64 = 4096;
/// The fixed seed of the random points.
const SEED: u64 = 0x9E37_79B9_7F4A_7C15;
/// The most candidates that one point may leave.
const CAP: usize = 32;
/// The most points that are tried.
const TRIES: usize = 200;
/// The most `x` values that one call of `random_point` tries before it gives up.
const POINT_TRIES: usize = 1000;
/// Below this `p` the baby-step method is not used: `point_count_bsgs` counts all points.
const BSGS_MIN_P: u64 = 101;

/// The size of the interval `p + 1 - 2 r ..= p + 1 + 2 r` with `r = isqrt(p) + 1`, and the
/// number `m` of baby steps.
fn plan(p: u64) -> (u64, u64) {
    let r = isqrt(p) + 1;
    let width = 4 * r + 1;
    (width, isqrt(width) / 2 + 1)
}

/// The length of the `work` slice that [`CurveFp::point_count_bsgs`] needs for the prime `p`:
/// the number of baby steps, about `1.4 p^(1/4)`. [`CurveFp::point_count`] sums Legendre
/// symbols for `p <= 4096` and ignores `work` there. Use it to size the slice for
/// [`CurveFp::point_count`].
///
/// # Usage
///
/// Use it to size the `work` slice of [`CurveFp::point_count`]. The unit is one `u64`.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::curve::point_count_work_len;
/// assert!(point_count_work_len(101) < point_count_work_len(1_000_003));
/// assert!(point_count_work_len(1_000_003) < 100);
/// ```
///
/// # See also
///
/// [`CurveFp::point_count`]; [baby-step giant-step](https://en.wikipedia.org/wiki/Baby-step_giant-step).
///
/// # References
///
/// - Method: `docs/methods/curve.md#point_count_work_len`
#[must_use]
pub fn point_count_work_len(p: u64) -> usize {
    usize::try_from(plan(p).1).unwrap_or(usize::MAX)
}

/// A splitmix64 step: the next value of the fixed pseudo random sequence.
fn next(state: &mut u64) -> u64 {
    *state = state.wrapping_add(SEED);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

impl CurveFp {
    /// A point from the fixed pseudo random sequence, or `None` when none of the first
    /// `POINT_TRIES` values of `x` has a nonzero square right side (the curve or its twist
    /// may have no such `x` for a small `p`).
    fn random_point(&self, state: &mut u64) -> Option<Point> {
        for _ in 0..POINT_TRIES {
            let x = next(state) % self.p;
            let r = self.rhs(x);
            if legendre(r, self.p) == 1 {
                if let Some(y) = sqrt_mod(r, self.p) {
                    return Some(Point::Affine { x, y });
                }
            }
        }
        None
    }

    /// The quadratic twist by the least non-residue `d`; `None` when `p` has no non-residue
    /// below `p` (only possible when `p` is not prime).
    fn twist(&self) -> Option<Self> {
        let mut d = 2;
        while d < self.p && legendre(d, self.p) != -1 {
            d += 1;
        }
        if d >= self.p {
            return None;
        }
        let d2 = mul_mod(d, d, self.p);
        Some(Self {
            a: mul_mod(self.a, d2, self.p),
            b: mul_mod(self.b, mul_mod(d2, d, self.p), self.p),
            p: self.p,
        })
    }

    /// The number of points with infinity, as `p + 1` plus the sum of the Legendre symbols
    /// of `x^3 + A x + B` over `x` in `0..p`. It takes about `p log p` steps.
    /// Use it for small `p` (a few thousand at most) and to check the other method.
    ///
    /// # Usage
    ///
    /// Use it for small `p` (a few thousand at most) and to check the other method.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_elliptic_modular::curve::CurveFp;
    /// let c = CurveFp::new(-16, 16, 5).unwrap();
    /// assert_eq!(c.point_count_legendre(), 8);
    /// ```
    ///
    /// # See also
    ///
    /// [`CurveFp::point_count`].
    /// See also [elliptic curve](https://en.wikipedia.org/wiki/Elliptic_curve).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/curve.md#curvefppoint_count_legendre`
    #[must_use]
    pub fn point_count_legendre(&self) -> u64 {
        let mut total = i64::try_from(self.p).unwrap_or(0) + 1;
        for x in 0..self.p {
            total += legendre(self.rhs(x), self.p);
        }
        u64::try_from(total).unwrap_or(0)
    }

    /// The number of points with infinity: [`CurveFp::point_count_legendre`] for
    /// `p <= 4096`, else [`CurveFp::point_count_bsgs`].
    /// Use it to get `a_p = p + 1 - count`. Give a `work` slice of at least
    ///
    /// # Usage
    ///
    /// Use it to get `a_p = p + 1 - count`. Give a `work` slice of at least
    /// [`point_count_work_len`] values (for `p <= 4096` it is not used). The largest
    /// `p` measured in the tests is in `docs/expansion/curves-over-prime-fields.md`.
    ///
    /// # Errors
    ///
    /// As [`CurveFp::point_count_bsgs`] for `p > 4096`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_elliptic_modular::curve::{CurveFp, point_count_work_len};
    /// let c = CurveFp::new(-16, 16, 10_007).unwrap();
    /// let mut work = vec![0_u64; point_count_work_len(10_007)];
    /// let n = c.point_count(&mut work).unwrap();
    /// assert!(n.abs_diff(10_008) <= 201);
    /// ```
    ///
    /// # See also
    ///
    /// [`crate::curve::frobenius_trace`].
    /// See also [elliptic curve](https://en.wikipedia.org/wiki/Elliptic_curve).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/curve.md#curvefppoint_count`
    pub fn point_count(&self, work: &mut [u64]) -> Result<u64, Error> {
        if self.p <= LEGENDRE_MAX {
            Ok(self.point_count_legendre())
        } else {
            self.point_count_bsgs(work)
        }
    }

    /// The number of points with infinity by baby steps and giant steps in the Hasse
    /// interval, with random points from a fixed seed. When more than one candidate is left,
    /// more points of the curve and of its quadratic twist cut the list (the two counts add
    /// to `2 p + 2`). The result is the same for every call.
    /// Use it for `p` above a few thousand; it needs about `p^(1/4)` values of `work` and
    ///
    /// # Usage
    ///
    /// Use it for `p` above a few thousand; it needs about `p^(1/4)` values of `work` and
    /// about `p^(1/4)` group operations. For `p < 101` it counts all points directly (as
    /// [`CurveFp::point_count_legendre`]) and `work` is not used.
    /// Every call ends: each random point tries at most 1000 values of `x`, and the
    /// quadratic twist search is bounded by `p`.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] when `work` is shorter than [`point_count_work_len`] (for
    /// `p >= 101`); [`Error::NoConvergence`] when 200 points leave more than one candidate,
    /// or when no random point can be found within the limit of tries.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_elliptic_modular::curve::CurveFp;
    /// let c = CurveFp::new(-16, 16, 1009).unwrap();
    /// let mut work = [0_u64; 16];
    /// assert_eq!(c.point_count_bsgs(&mut work).unwrap(), c.point_count_legendre());
    /// ```
    ///
    /// # See also
    ///
    /// [`CurveFp::point_count`].
    /// See also [elliptic curve](https://en.wikipedia.org/wiki/Elliptic_curve).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/curve.md#curvefppoint_count_bsgs`
    pub fn point_count_bsgs(&self, work: &mut [u64]) -> Result<u64, Error> {
        let p = self.p;
        if p < BSGS_MIN_P {
            return Ok(self.point_count_legendre());
        }
        let (width, m) = plan(p);
        let need = usize::try_from(m).unwrap_or(usize::MAX);
        let Some(table) = work.get_mut(..need) else {
            return Err(Error::InvalidInput {
                name: "work",
                reason: "shorter than the baby-step length of the prime",
            });
        };
        let lo = (p + 1).saturating_sub(2 * (isqrt(p) + 1)).max(1);
        let mut state = SEED ^ p;
        let mut cands = [0_u64; CAP];
        let mut n = 0;
        for _ in 0..TRIES {
            let Some(pt) = self.random_point(&mut state) else {
                return Err(Error::NoConvergence {
                    reason: "no random point found within the limit of tries",
                });
            };
            if let Some(k) = self.candidates(pt, lo, width, m, table, &mut cands) {
                n = k;
                break;
            }
        }
        let Some(twist) = self.twist() else {
            return Err(Error::NoConvergence {
                reason: "no quadratic non-residue below p",
            });
        };
        for i in 0..TRIES {
            if n == 1 {
                return cands.first().copied().ok_or(Error::NoValue {
                    reason: "no candidate",
                });
            }
            if n == 0 {
                break;
            }
            let on_twist = i % 2 == 1;
            let curve = if on_twist { &twist } else { self };
            let Some(pt) = curve.random_point(&mut state) else {
                return Err(Error::NoConvergence {
                    reason: "no random point found within the limit of tries",
                });
            };
            let mut kept = 0;
            for j in 0..n {
                let c = cands.get(j).copied().unwrap_or(0);
                let order = if on_twist { 2 * p + 2 - c } else { c };
                if curve.scalar_mul(pt, order) == Point::Infinity {
                    if let Some(slot) = cands.get_mut(kept) {
                        *slot = c;
                    }
                    kept += 1;
                }
            }
            n = kept;
        }
        Err(Error::NoConvergence {
            reason: "the candidate list did not shrink to one value",
        })
    }

    /// All `N` in the interval that start at `lo` with `N pt = O`; `None` when the point has
    /// a small order or leaves more than `CAP` values.
    fn candidates(
        &self,
        pt: Point,
        lo: u64,
        width: u64,
        m: u64,
        table: &mut [u64],
        out: &mut [u64; CAP],
    ) -> Option<usize> {
        let mut s = pt;
        for slot in table.iter_mut() {
            match s {
                Point::Infinity => return None,
                Point::Affine { x, .. } => *slot = x,
            }
            s = self.add(s, pt);
        }
        table.sort_unstable();
        if table.windows(2).any(|w| w.first() == w.get(1)) {
            return None;
        }
        let step = 2 * m + 1;
        let giant = self.scalar_mul(pt, step);
        if giant == Point::Infinity {
            return None;
        }
        let mut base = lo + m;
        let mut r = self.scalar_mul(pt, base);
        let mut count = 0;
        for _ in 0..width.div_ceil(step) {
            let found = match r {
                Point::Infinity => Some(base),
                Point::Affine { x, .. } => {
                    if table.binary_search(&x).is_ok() {
                        self.match_baby(pt, r, m, base)
                    } else {
                        None
                    }
                }
            };
            if let Some(c) = found {
                *out.get_mut(count)? = c;
                count += 1;
            }
            base += step;
            r = self.add(r, giant);
        }
        Some(count)
    }

    /// For `r = j pt` or `r = -j pt` with `1 <= j <= m`, the value `base - j` or `base + j`.
    fn match_baby(&self, pt: Point, r: Point, m: u64, base: u64) -> Option<u64> {
        let mut s = pt;
        for j in 1..=m {
            if s == r {
                return base.checked_sub(j);
            }
            if self.neg(s) == r {
                return Some(base + j);
            }
            s = self.add(s, pt);
        }
        None
    }
}
