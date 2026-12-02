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
