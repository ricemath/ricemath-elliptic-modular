//! The curve over a prime field and its group law.

use super::arith::{add_mod, inv_mod, is_prime, mul_mod, sub_mod};
use crate::error::Error;

/// A point of a curve over `F_p`: the point at infinity or a point with coordinates in
/// `0..p`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Point {
    /// The neutral element.
    Infinity,
    /// A point `(x, y)`.
    Affine {
        /// The `x` coordinate, in `0..p`.
        x: u64,
        /// The `y` coordinate, in `0..p`.
        y: u64,
    },
}

/// The curve `y^2 = x^3 + A x + B` over `F_p` for a prime `5 <= p < 2^62`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CurveFp {
    pub(super) a: u64,
    pub(super) b: u64,
    pub(super) p: u64,
}

/// `v mod p` for a signed `v`.
fn reduce(v: i64, p: u64) -> u64 {
    let r = i128::from(v).rem_euclid(i128::from(p));
    u64::try_from(r).unwrap_or(0)
}

impl CurveFp {
    /// Makes the curve with `A = a mod p`, `B = b mod p` over `F_p`.
    /// Use it for a prime of good reduction. The test of `p` is exact (Miller and Rabin
    ///
    /// # Usage
    ///
    /// Use it for a prime of good reduction. The test of `p` is exact (Miller and Rabin
    /// with 12 fixed bases, exact for every `u64`).
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] when `p < 5`, `p >= 2^62`, `p` is not prime, or
    /// `4 a^3 + 27 b^2` is 0 modulo `p` (a bad prime: the caller gives `a_p` there).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_elliptic_modular::curve::CurveFp;
    /// assert!(CurveFp::new(-16, 16, 5).is_ok());
    /// assert!(CurveFp::new(-16, 16, 9).is_err());
    /// assert!(CurveFp::new(-16, 16, 37).is_err());
    /// ```
    ///
    /// # See also
    ///
    /// [`CurveFp::point_count`], [`crate::curve::Curve::new`].
    /// See also [elliptic curve](https://en.wikipedia.org/wiki/Elliptic_curve).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/curve.md#curvefpnew`
    pub fn new(a: i64, b: i64, p: u64) -> Result<Self, Error> {
        if !(5..1_u64 << 62).contains(&p) {
            return Err(Error::InvalidInput {
                name: "p",
                reason: "must satisfy 5 <= p < 2^62",
            });
        }
        if !is_prime(p) {
            return Err(Error::InvalidInput {
                name: "p",
                reason: "must be prime",
            });
        }
        let (a, b) = (reduce(a, p), reduce(b, p));
        let a3 = mul_mod(mul_mod(a, a, p), a, p);
        let d = add_mod(mul_mod(4, a3, p), mul_mod(27, mul_mod(b, b, p), p), p);
        if d == 0 {
            return Err(Error::InvalidInput {
                name: "a, b",
                reason: "singular modulo p (bad prime)",
            });
        }
        Ok(Self { a, b, p })
    }

    /// The prime `p`.
    /// Use it to read back the field.
    ///
    /// # Usage
    ///
    /// Use it to read back the field.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_elliptic_modular::curve::CurveFp;
    /// assert_eq!(CurveFp::new(1, 1, 7).unwrap().modulus(), 7);
    /// ```
    ///
    /// # See also
    ///
    /// [`CurveFp::new`].
    /// See also [elliptic curve](https://en.wikipedia.org/wiki/Elliptic_curve).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/curve.md#curvefpmodulus`
    #[must_use]
    pub fn modulus(&self) -> u64 {
        self.p
    }

    /// `x^3 + A x + B mod p`.
    pub(super) fn rhs(&self, x: u64) -> u64 {
        let x2 = mul_mod(x, x, self.p);
        let t = add_mod(x2, self.a, self.p);
        add_mod(mul_mod(t, x, self.p), self.b, self.p)
    }

    /// Tells whether `pt` is on the curve (infinity is; coordinates must be below `p`).
    /// Use it to check a point before you add it.
    ///
    /// # Usage
    ///
    /// Use it to check a point before you add it.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_elliptic_modular::curve::{CurveFp, Point};
    /// let c = CurveFp::new(1, 1, 7).unwrap();
    /// assert!(c.is_on_curve(Point::Infinity));
    /// assert!(c.is_on_curve(Point::Affine { x: 0, y: 1 }));
    /// assert!(!c.is_on_curve(Point::Affine { x: 0, y: 2 }));
    /// ```
    ///
    /// # See also
    ///
    /// [`CurveFp::add`].
    /// See also [elliptic curve](https://en.wikipedia.org/wiki/Elliptic_curve).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/curve.md#curvefpis_on_curve`
    #[must_use]
    pub fn is_on_curve(&self, pt: Point) -> bool {
        match pt {
            Point::Infinity => true,
            Point::Affine { x, y } => {
                x < self.p && y < self.p && mul_mod(y, y, self.p) == self.rhs(x)
            }
        }
    }

    /// The negative `-pt`.
    /// Use it with [`CurveFp::add`] for a difference.
    ///
    /// # Usage
    ///
    /// Use it with [`CurveFp::add`] for a difference.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_elliptic_modular::curve::{CurveFp, Point};
    /// let c = CurveFp::new(1, 1, 7).unwrap();
    /// assert_eq!(c.neg(Point::Affine { x: 0, y: 1 }), Point::Affine { x: 0, y: 6 });
    /// ```
    ///
    /// # See also
    ///
    /// [`CurveFp::add`].
    /// See also [elliptic curve](https://en.wikipedia.org/wiki/Elliptic_curve).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/curve.md#curvefpneg`
    #[must_use]
    pub fn neg(&self, pt: Point) -> Point {
        match pt {
            Point::Infinity => Point::Infinity,
            Point::Affine { x, y } => Point::Affine {
                x,
                y: sub_mod(0, y, self.p),
            },
        }
    }

    /// The sum `p1 + p2` (chord and tangent). Both points must be on the curve; this is
    /// not checked.
    /// Use it for the group law.
    ///
    /// # Usage
    ///
    /// Use it for the group law.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_elliptic_modular::curve::{CurveFp, Point};
    /// let c = CurveFp::new(1, 1, 7).unwrap();
    /// let p = Point::Affine { x: 0, y: 1 };
    /// assert_eq!(c.add(p, c.neg(p)), Point::Infinity);
    /// assert_eq!(c.add(p, p), c.double(p));
    /// ```
    ///
    /// # See also
    ///
    /// [`CurveFp::double`], [`CurveFp::scalar_mul`].
    /// See also [elliptic curve](https://en.wikipedia.org/wiki/Elliptic_curve).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/curve.md#curvefpadd`
    #[must_use]
    pub fn add(&self, p1: Point, p2: Point) -> Point {
        let p = self.p;
        match (p1, p2) {
            (Point::Infinity, q) | (q, Point::Infinity) => q,
            (Point::Affine { x: x1, y: y1 }, Point::Affine { x: x2, y: y2 }) => {
                if x1 == x2 {
                    return if add_mod(y1, y2, p) == 0 {
                        Point::Infinity
                    } else {
                        self.double(p1)
                    };
                }
                let l = mul_mod(sub_mod(y2, y1, p), inv_mod(sub_mod(x2, x1, p), p), p);
                let x3 = sub_mod(sub_mod(mul_mod(l, l, p), x1, p), x2, p);
                let y3 = sub_mod(mul_mod(l, sub_mod(x1, x3, p), p), y1, p);
                Point::Affine { x: x3, y: y3 }
            }
        }
    }

    /// The double `2 pt`. The point must be on the curve; this is not checked.
    /// Use it for the tangent step of the group law.
    ///
    /// # Usage
    ///
    /// Use it for the tangent step of the group law.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_elliptic_modular::curve::{CurveFp, Point};
    /// let c = CurveFp::new(1, 1, 7).unwrap();
    /// let d = c.double(Point::Affine { x: 0, y: 1 });
    /// assert!(c.is_on_curve(d));
    /// ```
    ///
    /// # See also
    ///
    /// [`CurveFp::add`].
    /// See also [elliptic curve](https://en.wikipedia.org/wiki/Elliptic_curve).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/curve.md#curvefpdouble`
    #[must_use]
    pub fn double(&self, pt: Point) -> Point {
        let p = self.p;
        match pt {
            Point::Infinity => Point::Infinity,
            Point::Affine { x, y } => {
                if y == 0 {
                    return Point::Infinity;
                }
                let x2 = mul_mod(x, x, p);
                let top = add_mod(mul_mod(3, x2, p), self.a, p);
                let l = mul_mod(top, inv_mod(mul_mod(2, y, p), p), p);
                let x3 = sub_mod(mul_mod(l, l, p), mul_mod(2, x, p), p);
                let y3 = sub_mod(mul_mod(l, sub_mod(x, x3, p), p), y, p);
                Point::Affine { x: x3, y: y3 }
            }
        }
    }

    /// The multiple `k pt` by double and add. The point must be on the curve.
    /// Use it to test the order of a point. `k = 0` gives infinity.
    ///
    /// # Usage
    ///
    /// Use it to test the order of a point. `k = 0` gives infinity.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_elliptic_modular::curve::{CurveFp, Point};
    /// let c = CurveFp::new(1, 1, 7).unwrap();
    /// let q = Point::Affine { x: 0, y: 1 };
    /// assert_eq!(c.scalar_mul(q, 0), Point::Infinity);
    /// assert_eq!(c.scalar_mul(q, 2), c.double(q));
    /// ```
    ///
    /// # See also
    ///
    /// [`CurveFp::add`].
    /// See also [elliptic curve](https://en.wikipedia.org/wiki/Elliptic_curve).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/curve.md#curvefpscalar_mul`
    #[must_use]
    pub fn scalar_mul(&self, pt: Point, k: u64) -> Point {
        let mut acc = Point::Infinity;
        let mut base = pt;
        let mut k = k;
        while k > 0 {
            if k & 1 == 1 {
                acc = self.add(acc, base);
            }
            base = self.double(base);
            k >>= 1;
        }
        acc
    }
}
