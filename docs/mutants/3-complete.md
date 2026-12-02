Previously uncaught: 35; killed by this row: 29; equivalent: 6.

The tests in `tests/mutants_3_complete.rs` exercise both float widths, principal
values near overflow, period restoration, signed zero, and endpoint domains.
References use exact identities or independent quadrature of the defining
integrand; no fixture values were added or changed.

The following substitutions are equivalent on the validated domain:

| Location | Mutation | Reason |
|---|---|---|
| `src/complete.rs:120:23`, `ellipe` | `*` to `+` | Both operands are exactly two, so both expressions give exactly four in either float type. |
| `src/complete.rs:131:35`, `ellipe` | `*` to `/` | Both thresholds stop after the mean and accumulated correction have stabilized at representable precision, so any additional iterations leave the returned value unchanged. |
| `src/complete.rs:267:10`, `carlson_rc` | `<` to `<=` | Both signs of zero y are rejected before this comparison, so equality is unreachable. |
| `src/complete.rs:315:18`, `incomplete` | `>` to `>=` | At m=0 the function returns phi before this branch, so equality is unreachable. |
| `src/complete.rs:493:18`, `ellippi_incomplete` | `>` to `>=` | At m=0 both branches compute exactly one, since finite sine and cosine squared are multiplied by zero. |
| `src/complete.rs:498:18`, `ellippi_incomplete` | `>` to `>=` | At n=0 both branches compute exactly one, since finite sine and cosine squared are multiplied by zero. |

Targeted regression coverage for the supplied list:

| Location | Mutations | Test |
|---|---|---|
| `carlson_rc:271:30` | delete `-` | `rc_principal_values_at_overflow_scaling_boundaries` |
| `carlson_rc:271:34` | `>` to `<`, `==` | `rc_principal_values_at_overflow_scaling_boundaries` |
| `carlson_rc:271:34` | `>` to `>=` | `rc_exact_threshold_respects_power_of_four_homogeneity_bits` |
| `carlson_rc:271:43` | `*` to `+`, `/` | `rc_principal_values_at_overflow_scaling_boundaries` |
| `carlson_rc:276:19,31` | `*` to `/` | `rc_principal_values_at_overflow_scaling_boundaries` |
| `carlson_rc:277:63,73` | `*` to `/` | `rc_principal_values_at_overflow_scaling_boundaries` |
| `carlson_rc:285:63` | `*` to `/` | `carlson_tails_near_equal_arguments` |
| `incomplete:303:17` | `-` to `+` | `zero_amplitude_has_canonical_positive_zero` |
| `incomplete:304:48` | `||` to `&&` | `singular_period_reports_the_crossed_pole` |
| `incomplete:315:18` | `>` to `<`, `==` | `negative_parameters_at_small_amplitudes_remain_bounded`, `endpoint_complements_survive_sine_rounding` |
| `carlson_rj:389:65` | `*` to `/` | `carlson_tails_near_equal_arguments` |
| `carlson_rg:432:28` | `*` to `+`, `/` | `rg_positive_argument_lost_only_during_normalization` |
| `ellippi:455:41,54` | `-` to `+`, `/`; `*` to `+` | `singularities_periods_and_near_one_endpoints` |
| `ellippi_incomplete:482:41,54` | `-` to `+`, `/`; `*` to `+` | `singularities_periods_and_near_one_endpoints` |
| `ellippi_incomplete:486:17` | `-` to `+` | `zero_amplitude_has_canonical_positive_zero` |
| `ellippi_incomplete:493:18,498:18` | `>` to `<`, `==` | `negative_parameters_at_small_amplitudes_remain_bounded`, `endpoint_complements_survive_sine_rounding` |

The stopping-threshold substitution in E was additionally checked against the
original Rust implementation for two million f32 inputs spanning positive and
negative finite parameters; no returned value or status differed, although the
threshold can change the internal iteration count, which the API does not expose.

`endpoint_complements_survive_sine_rounding` independently integrates the defining
first-kind integral after theta=asin(tanh(u)) and checks the elementary m=0
third-kind antiderivative; these tests distinguish the `>` to `==` endpoint
mutations without tolerances that hide the lost complement.

Cargo-mutants 27.1.0: initial full scan 487 tested, 427 caught, 48 unviable,
12 missed; final `--iterate` rerun caught six of those twelve and left exactly
the six equivalent substitutions above, with no timeouts in either run.
