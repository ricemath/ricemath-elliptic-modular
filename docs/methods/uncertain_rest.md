# Remaining measured forms

## euler_factor_u

Prime `p`, Frobenius trace `a_p`, and the reduction flag are exact settings. Only the
real exponent `s` is measured. Differentiate the denominator of the existing Euler
factor definition: with `t = a_p exp(-s ln p)` and
`q = good exp((1-2s) ln p)`, `df/ds = -ln(p) (t-2q) f²`.
The standard deviation is `|df/ds| std_dev(s)`. Zero input deviation requires no finite
slope. The value is obtained directly from the plain function, without recomputation.

Precision: f64, first-order analytic propagation. The test
`tests/uncertain_rest.rs::euler_factor_matches_analytic_derivative_and_plain_bits`
checks both reduction flags, several exponents, exact inputs, and plain errors.

## jacobi_sn_cn_dn_complex_u

The inputs are three independent measured real fields: `z.re`, `z.im`, and `m`.
The outputs are the six marginal uncertain values in order
`[sn.re, sn.im, cn.re, cn.im, dn.re, dn.im]`. Output fields share inputs and can be
correlated; these marginal deviations must not be used as independent inputs in
later propagation. Callers who need that correlation should propagate the original
inputs through the whole calculation or sample them together.

Each partial derivative uses the central-difference procedure in
`src/numeric_slope.rs`: second-order left and right slopes must agree, as must two
central step widths. A domain endpoint uses agreeing one-sided estimates. Failure
to find a finite slope returns unavailable uncertainty. An exact input is not
varied. A domain failure within two standard deviations gives a near-limit warning.
The nominal result is a separate plain call in the original input type.

Precision: plain result bits in f32 or f64; slopes and the root-sum-of-squares are
computed in f64 and rounded once. This estimates first-order standard deviations;
it does not bound nonlinear effects or guarantee convergence near poles. Finite
sampling can miss discontinuities narrower than the steps used.

The tests in `tests/uncertain_rest.rs` check argument derivatives using
`sn′=cn dn`, `cn′=-sn dn`, `dn′=-m sn cn`, and the Cauchy-Riemann equations.
They also check the parameter derivative, independent-input sampling, the zero
argument, exact inputs, parameter endpoints, plain errors, and value bits in both
precisions. Existing fixture replay checks the underlying plain functions.

## jacobi_sn_complex_u

Select `[sn.re, sn.im]` from the common measured computation above.

Precision: the same plain bits and f64 slope calculation as the six-field form.
An example is in the function's Rustdoc.

## jacobi_cn_complex_u

Select `[cn.re, cn.im]` from the common measured computation above.

Precision: the same plain bits and f64 slope calculation as the six-field form.
An example is in the function's Rustdoc.

## jacobi_dn_complex_u

Select `[dn.re, dn.im]` from the common measured computation above.

Precision: the same plain bits and f64 slope calculation as the six-field form.
An example is in the function's Rustdoc.

## Existing helpers

`near_limit`, `seam`, and `require_slope` already consume standard deviations or
propagation slopes; they do not compute an independent measured output.
`round_once` converts the internal f64 result to the requested precision. Its
rounding steps are not a differentiable physical measurement. Their reasons are
recorded in `docs/number-forms/uncertain.tsv`.
