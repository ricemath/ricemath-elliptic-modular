Previously uncaught: 1; killed by this row: 1; equivalent: 0.

The reported mutant is distinguishable; there are no equivalent mutants to list.

| Location | Mutation | Observable difference |
|---|---|---|
| `src/eta.rs:87:35`, `dedekind_eta` | `/` to `*` in the stopping threshold | The larger threshold stops after the second factor at `tau = 1/256 + i`, omitting terms that change the small imaginary component in f32. |

`tests/mutants_2_eta.rs::eta_imaginary_component_retains_small_product_terms`
checks the exact identity `eta^24 = Delta` using the independent discriminant
implementation in f64. At this input the principal 24th root selects eta, and
no modular reduction is needed. The comparison bounds the imaginary component
by twice f32 epsilon times its magnitude, rather than by the magnitude of the
whole complex result. The original implementation passes in under 0.01 seconds;
the targeted cargo-mutants 27.1.0 run catches the mutation.

The initial full scan also found a newer E2 mutant outside the supplied list:

| Location | Mutation | Observable difference |
|---|---|---|
| `src/eta.rs:148:40`, `eisenstein_e2` | `/` to `*` in the stopping threshold | The larger threshold stops after the second series term at `tau = i`, omitting terms needed for f32 agreement with the exact value `E2(i) = 3/pi`. |

`e2_at_i_retains_small_series_terms` tests this exact value independently of the
series implementation. This additional finding is separate from the one
previously uncaught eta mutant counted above.

Final full scan with cargo-mutants 27.1.0: 80 mutants tested, 63 caught,
17 unviable, no MISSED mutants and no TIMEOUT mutants. Both threshold
mutations above are caught; neither is equivalent.
