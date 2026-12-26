# Methods: complex.rs

The type `Complex<T>` holds `re` and `im`, two values of a `Float` type. Every function below is a definition
or a one-line helper. The transcendental parts go through the `Float` trait (so through `libm`).

## Complex::new
Builds `z = re + i im` from the two parts. No check, no error. Unit: the unit of the parts.

## Complex::from_real
Builds `z = re + 0 i`. No error.

## Complex::zero
The value `0 + 0 i`.

## Complex::one
The value `1 + 0 i`.

## Complex::i
The imaginary unit `0 + 1 i`.

## Complex::conj
`conj(z) = re - i im`: the sign of `im` changes. No error.

## Complex::scale
`k z = (k re) + i (k im)` for a real `k`. A product that overflows gives an infinity; there is no check.

## Complex::norm_sqr
`|z|^2 = re^2 + im^2`. It can overflow or underflow; use `abs` when the range matters.

## Complex::abs
`|z| = hypot(re, im)`: the `Float` hypotenuse function, which avoids the overflow of `re^2 + im^2`.

## Complex::arg
`arg z = atan2(im, re)`, in `(-pi, pi]`, with the signed-zero rule of `atan2`.

## Complex::is_finite
True when `re` and `im` are both finite (no infinity, no NaN).

## Complex::exp
`e^z = e^re (cos im + i sin im)`. A large `re` overflows; there is no check.

## Complex::ln
Principal logarithm: `ln z = ln |z| + i arg z`, so the imaginary part is in `(-pi, pi]`.

## Complex::sqrt
Principal square root, with `r = |z|`. For `z = 0` the result is `0 + i im` (the sign of a zero is kept).
For `re >= 0`: `t = sqrt((r + re) / 2)` and the result is `t + i im / (2 t)`.
For `re < 0`: `t = sqrt((r - re) / 2)` and the result is `|im| / (2 t) + i s t`, with `s = -1` when `im` is
negative (or a negative zero) and `s = +1` otherwise. The real part is never negative. The form avoids the
cancellation of `r - |re|`.
