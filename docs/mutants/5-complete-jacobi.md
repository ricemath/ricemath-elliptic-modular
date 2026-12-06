Previously uncaught: 14; killed: pending verification; equivalent: pending verification.

Locations below give the original report line followed by the current line where it moved.
Production code is unchanged. The requested replacements are replayed with cargo-mutants 27.1.0.

| Location | Mutation | Code fact |
|---|---|---|
| `complete.rs:120`, `ellipe` | `*` → `+` | Both `2 * 2` and `2 + 2` are exactly four in both supported binary types. |
| `complete.rs:131`, `ellipe` | `*` → `/` | Convergence analysis pending. |
| `complete.rs:267`, `carlson_rc` | `<` → `<=` | The preceding `y == 0` check rejects both signed zeros before this branch. |
| `complete.rs:315`, `incomplete` | `>` → `>=` | At the only differing input, `m == 0`, the function has already returned `phi`. |
| `complete.rs:493`, `ellippi_incomplete` | `>` → `>=` | At either signed zero for `m`, both expressions for `y` evaluate to exactly one. |
| `complete.rs:498`, `ellippi_incomplete` | `>` → `>=` | At either signed zero for `n`, both expressions for `p` evaluate to exactly one. |
| `jacobi.rs:92` → `91`, `sn_cn_dn_am` | `*` → `/` | Convergence analysis pending. |
| `jacobi.rs:101` → `97`, `sn_cn_dn_am` | `*` → `+` | Both `2 * 2` and `2 + 2` in the denominator evaluate to exactly four. |
| `jacobi.rs:310` → `307`, `jacobi_sn_cn_dn_any_m` | `>` → `>=` | At `m == 1`, the reciprocal transformation has scale one and swaps the identical `cn` and `dn` endpoints. |
| `jacobi.rs:314` → `311`, `jacobi_sn_cn_dn_any_m` | `<` → `<=` | At either signed zero for `m`, the transformed parameter is zero, the scale is one, and `dn` is exactly one, preserving all three result bits. |
| `modular_group.rs:174` → `205`, `reduce_tau` | `<` → `<=` (column 51) | If `c == 0`, determinant one requires `d` to be nonzero, so equality cannot select another branch. |
| `modular_group.rs:174` → `205`, `reduce_tau` | `<` → `==` (column 51) | With `c == 0`, `d` is one because shifts keep the imaginary part fixed and each inversion strictly increases it, precluding a return to a matrix with `c == 0`. |
| `nome.rs:159`, `parameter_from_nome` | `<` → `<=` | Convergence analysis pending. |
| `nome.rs:159`, `parameter_from_nome` | `/` → `*` | Convergence analysis pending. |

The former timeout at `jacobi.rs:110` (`j -= 1` → `j /= 1`) had no decreasing
counter after mutation and could repeat indefinitely for positive `j`; the current
code at lines 106–108 instead uses a finite reversed slice iterator with at most
29 elements, so that mutation is no longer generated. The preceding Landen loop
has checked accesses into arrays of length 30 and returns `NoConvergence` if exhausted.
No production change is needed for this historical timeout.
