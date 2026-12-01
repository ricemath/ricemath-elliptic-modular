Implement the four theta z derivatives using the existing reduction and value checks.
Generate independent high precision reference data and add Rust replay and identity tests first.
Keep changes within the assigned file set and this required progress note.
Run the focused tests, then the project gate, and record any limitations.
Read the plan, provenance, reduction, spec checker and gate; the prescribed oracle interpreter is absent and system Python lacks mpmath. Checking local interpreters while preparing tests and the generator.
Generated both fixture files with a local oracle environment; the unreduced 120-digit series agrees with route O. Confirmed missing-function failure before implementation. Four derivative tests and all twelve existing theta tests now pass; preparing spec and strict lint checks.
Strict Rust lint required a small extraction of shared input validation; new generator lint is clean. Focused replay and identities pass; the full repository gate is running.
Finished: focused tests pass in both precisions, all existing tests and no_std checks pass, and the gate ends GATE GREEN. The gate also reports existing lint-baseline mismatches in unchanged examples/validation_report.rs and tests/jacobi_complex.rs. Protected paths are unchanged; total added lines remain below 400.
