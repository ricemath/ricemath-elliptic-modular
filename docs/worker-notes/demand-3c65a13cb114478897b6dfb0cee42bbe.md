Review the merged Jacobi implementation and its generator against the task and repository rules.
Reduce generator function count by reusing existing oracle helpers where appropriate.
Use the designated oracle Python to regenerate reference data without hand edits.
Run focused Rust tests and the project gate; report any remaining checker limitation without suppression.
Focused Rust replay and property tests pass; designated Python imports all oracle dependencies. Inlined generator helpers to remove two function definitions, retaining existing formatting, tolerance and derivative helpers.
Regenerated both data files with the required Python; output is byte-identical. Pyright resolves imports with that interpreter; an inferred callable union after inlining required an explicit callable annotation. Gate is running.
Gate ended GATE GREEN, including Rust tests, no_std, docs and target build. It reported existing lint-baseline mismatches in examples/validation_report.rs and tests/jacobi_complex.rs; both are outside scope and unchanged. Finalizing callable types for the two numeric routes.
Final Pyright check with the designated Python: zero errors, warnings or informational findings; Ruff passes. Generator now defines zero functions (two fewer), reuses existing helpers, and all six task files total 397 lines. Regenerated data matches the merged output; protected files match the supplied base.
Completed: generator budget reduced by two functions; designated-interpreter Pyright and Ruff clean; generated rows unchanged; focused tests and final gate pass with GATE GREEN. Existing out-of-scope lint-baseline notices remain reported without suppression.
