Review the merged Jacobi implementation and its generator against the task and repository rules.
Reduce generator function count by reusing existing oracle helpers where appropriate.
Use the designated oracle Python to regenerate reference data without hand edits.
Run focused Rust tests and the project gate; report any remaining checker limitation without suppression.
Focused Rust replay and property tests pass; designated Python imports all oracle dependencies. Inlined generator helpers to remove two function definitions, retaining existing formatting, tolerance and derivative helpers.
