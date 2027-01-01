# Measured L-series exponent

## l_series_u

The integer coefficients are exact settings and `s` is the measured real input.
Differentiate the finite sum defined by `l_series` term by term:
`df/ds = -sum a_n ln(n) n^-s`. First-order propagation gives
`std_dev(f) = |df/ds| std_dev(s)`. An exact exponent skips the derivative.
The existing analytic propagation helper validates the resulting standard deviation.

`UncertainLValue.value` holds the partial sum, its standard deviation, and a
near-limit warning if two standard deviations reach `s = 3/2`.
`UncertainLValue.tail_bound` is the plain truncation bound at the nominal exponent.
It is not a standard deviation: uncertainty in omitted terms or in this bound is
not propagated. The bound can be infinite, just as for the plain function.

Precision: the value and tail bound come directly from `l_series`, preserving
both fields bit for bit. The slope is summed in f64 through `libm`. This is a
first-order approximation; it does not describe nonlinear effects for large
input deviations. The function's Rustdoc contains a complete example.

`tests/uncertain_marks_2.rs` checks the analytic derivative independently using
powers, nominal value bits, finite and infinite tail bounds, zero derivatives,
exact inputs, domain warnings, and plain errors. The existing `tests/curve.rs`
fixture replay validates the underlying plain sums. No additional reference
source or fixture values are needed for differentiation of this finite sum.
