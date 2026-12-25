//! Integer helpers for the curve module: modular arithmetic through `u128`, a square root
//! and a primality test. Crate-internal, no allocation.

/// `a + b mod p` for `a, b < p < 2^63`.
pub(super) fn add_mod(a: u64, b: u64, p: u64) -> u64 {
    let s = a + b;
    if s >= p { s - p } else { s }
}

/// `a - b mod p` for `a, b < p < 2^63`.
pub(super) fn sub_mod(a: u64, b: u64, p: u64) -> u64 {
    if a >= b { a - b } else { a + p - b }
}

/// `a * b mod p`, the product through `u128`.
pub(super) fn mul_mod(a: u64, b: u64, p: u64) -> u64 {
    let r = u128::from(a) * u128::from(b) % u128::from(p);
    u64::try_from(r).unwrap_or(0)
}

/// `a^e mod p` by square and multiply.
pub(super) fn pow_mod(a: u64, mut e: u64, p: u64) -> u64 {
    let mut base = a % p;
    let mut acc = 1 % p;
    while e > 0 {
        if e & 1 == 1 {
            acc = mul_mod(acc, base, p);
        }
        base = mul_mod(base, base, p);
        e >>= 1;
    }
    acc
}

/// The inverse of `a` modulo the prime `p` (Fermat); `a` must not be 0 mod `p`.
pub(super) fn inv_mod(a: u64, p: u64) -> u64 {
    pow_mod(a, p - 2, p)
}

/// The Legendre symbol `(a / p)` for an odd prime `p`: 0, 1 or -1.
pub(super) fn legendre(a: u64, p: u64) -> i64 {
    match pow_mod(a % p, (p - 1) / 2, p) {
        0 => 0,
        1 => 1,
        _ => -1,
    }
}

/// A square root of `a` modulo the odd prime `p` when `(a / p) = 1` (Tonelli and Shanks).
pub(super) fn sqrt_mod(a: u64, p: u64) -> Option<u64> {
    let a = a % p;
    if a == 0 {
        return Some(0);
    }
    if legendre(a, p) != 1 {
        return None;
    }
    let mut q = p - 1;
    let mut s = 0_u32;
    while q % 2 == 0 {
        q /= 2;
        s += 1;
    }
    let mut z = 2_u64;
    while legendre(z, p) != -1 {
        z += 1;
    }
    let mut m = s;
    let mut c = pow_mod(z, q, p);
    let mut t = pow_mod(a, q, p);
    let mut r = pow_mod(a, q.div_ceil(2), p);
    while t != 1 {
        let mut i = 0_u32;
        let mut t2 = t;
        while t2 != 1 {
            t2 = mul_mod(t2, t2, p);
            i += 1;
            if i >= m {
                return None;
            }
        }
        let mut b = c;
        for _ in 0..(m - i - 1) {
            b = mul_mod(b, b, p);
        }
        m = i;
        c = mul_mod(b, b, p);
        t = mul_mod(t, c, p);
        r = mul_mod(r, b, p);
    }
    Some(r)
}

/// The integer square root: the largest `r` with `r * r <= n`.
pub(super) fn isqrt(n: u64) -> u64 {
    let mut n = n;
    let mut r = 0_u64;
    let mut bit = 1_u64 << 62;
    while bit > n {
        bit >>= 2;
    }
    while bit != 0 {
        if n >= r + bit {
            n -= r + bit;
            r = (r >> 1) + bit;
        } else {
            r >>= 1;
        }
        bit >>= 2;
    }
    r
}

/// Miller and Rabin test with the first twelve primes as bases: exact for every `u64`.
pub(super) fn is_prime(n: u64) -> bool {
    const BASES: [u64; 12] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37];
    if n < 2 {
        return false;
    }
    for q in BASES {
        if n == q {
            return true;
        }
        if n % q == 0 {
            return false;
        }
    }
    let mut d = n - 1;
    let mut s = 0_u32;
    while d % 2 == 0 {
        d /= 2;
        s += 1;
    }
    'bases: for a in BASES {
        let mut x = pow_mod(a, d, n);
        if x == 1 || x == n - 1 {
            continue;
        }
        for _ in 1..s {
            x = mul_mod(x, x, n);
            if x == n - 1 {
                continue 'bases;
            }
        }
        return false;
    }
    true
}

/// `v` as `f64` (rounded to nearest above 2^53).
pub(super) fn u64_to_f64(v: u64) -> f64 {
    let hi = u32::try_from(v >> 32).unwrap_or(u32::MAX);
    let lo = u32::try_from(v & 0xFFFF_FFFF).unwrap_or(0);
    f64::from(hi) * 4_294_967_296.0 + f64::from(lo)
}

/// `v` as `f64`.
pub(super) fn i64_to_f64(v: i64) -> f64 {
    let m = u64_to_f64(v.unsigned_abs());
    if v < 0 { -m } else { m }
}

/// `v` as `f64`.
pub(super) fn i128_to_f64(v: i128) -> f64 {
    let u = v.unsigned_abs();
    let hi = u64::try_from(u >> 64).unwrap_or(u64::MAX);
    let lo = u64::try_from(u & u128::from(u64::MAX)).unwrap_or(0);
    let m = u64_to_f64(hi) * 4_294_967_296.0 * 4_294_967_296.0 + u64_to_f64(lo);
    if v < 0 { -m } else { m }
}

/// The greatest common divisor of two `u128` values.
pub(super) fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_checks() {
        assert!(is_prime(2_305_843_009_213_693_951));
        assert!(!is_prime(3_215_031_751));
        assert_eq!(isqrt(99), 9);
        assert_eq!(isqrt(100), 10);
        let r = sqrt_mod(10, 13).unwrap_or(0);
        assert_eq!(mul_mod(r, r, 13), 10);
        assert_eq!(mul_mod(inv_mod(3, 7), 3, 7), 1);
    }
}
