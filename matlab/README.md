# MATLAB and Octave

The package calls the C library through one MEX gateway. See
[the MATLAB guide](../docs/matlab.md) for installation, all public calls and results.
Generated wrappers live in `generated/+ricemath/+ellipticmodular/`; regenerate them
with `python3 -I tools/matlab/gen_mex.py` rather than editing them.

The additional C bindings are:

| Function | Inputs | Result |
| --- | --- | --- |
| `curve_is_prime` | unsigned `n` array | `int32` prime flags |
| `curve_point_count` | signed `a, b`, unsigned `p` arrays | `uint64` counts |
| `curve_point_count_bsgs` | signed `a, b`, unsigned `p` arrays | `uint64` counts |
| `curve_point_count_work_len` | unsigned `p` array | `uint64` work lengths |
| `l_coefficients` | equal-length `ap, bad` integer vectors | `int64` coefficients |
| `l_series` | integer coefficient vector, real scalar `s` | `value, tail_bound` struct |
| `l_value_at_1` | coefficient vector, conductor, root number | `value, tail_bound` struct |
| `reduce_max_steps` | none | `uint64` limit |
| `theta_q_max` | none | double limit |

Call these as `ricemath.ellipticmodular.<function>(...)`. Point-count buffers are
allocated internally. Use `uint64` to preserve full-width unsigned inputs and
`int64` for signed values. The `l_` calls consume vectors and scalar parameters;
other array calls broadcast singleton dimensions. All nine calls use the C
precision and have no f32 variant.

`tests/test_language_gaps.m` replays `tests/data/curve.tsv` for point counts,
coefficients and L-values, and checks input boundaries. `tests/run_tests.m`
discovers every `test_*.m` file when the MATLAB step of the project gate runs.
