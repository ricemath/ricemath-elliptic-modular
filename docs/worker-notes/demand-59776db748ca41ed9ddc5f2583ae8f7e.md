Inspect the five target modules and existing reference fixtures.
Add tests for observable mutation differences; document equivalent mutations.
Keep production code unchanged and validate with focused tests and the project gate.
Started the 791-candidate mutation scan; inspecting exact boundaries and pole detection.
Added exact lattice and theta overflow tests; focused build running.
Focused regressions pass in 0.08 seconds; selected mutation run started to check precise coverage.
Nome sweeps found bit differences for both high-order mutants, so neither is equivalent.
Added independent wide-arithmetic defining-integral reference for nome and exact real-period regression.
The original reverse Landen loop mutant timed out: dividing j by one leaves its loop unbounded.
Initial selected run: seven caught; strengthened nome, period, Jacobi and overflow checks now under mutation test.
Project gate running; selected 19-mutant run includes all target survivors.
Five focused tests pass in 0.09 seconds; clippy passes. Investigating the Landen rounding boundary independently.
Confirmed new exact-period test kills the real-coordinate sign mutation; pole tests kill the lattice-index mutation.
No tiny-u rounding discriminator found; trying the independent local Jacobi Taylor expansion.
- 2026-12-02T23:05:23Z launcher: no commit for 60 s; 606 s elapsed. Files changed so far: docs/mutants/4-modular-jacobi.md, docs/worker-notes/demand-59776db748ca41ed9ddc5f2583ae8f7e.md, tests/mutants_4_modular_jacobi.rs.
Confirmed both nome changes affect rounding; the minus mutation is now caught by the independent integral reference.
Selected validation finished: 11 caught, seven equivalent, one unresolved Landen threshold; report records each row and the unbounded timeout.
All workspace and no_std host tests passed; gate reached Go checks. Production source comparison is clean.
Broad scan observed at 165/791 candidates; full scans remain incomplete, with every observed survivor documented.
Gate stopped because staticcheck could not write its default cache; rerun with XDG_CACHE_HOME and Go lint cache under target.
Second broad scan started; gate rerun uses writable tool caches. No production source was edited.
Final review: tests and report total below 400 lines; no fixture, dependency or production changes.
Both broad scans interrupted; selected scan is complete. Gate rerun passed Rust, no_std, C, and is completing Go lint checks.
Go lint passes with writable caches; waiting for race tests and cross builds before recording final gate status.
Final: gate exits zero with GATE GREEN using writable caches; 11 target mutants caught, seven equivalent, one unresolved; broad scans incomplete.
