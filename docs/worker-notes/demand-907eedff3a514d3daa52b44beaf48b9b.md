Implement table-oriented batch calls using the scalar functions as the definition.
Read the plan and binding conventions, then write failing bit-comparison tests first.
Add allocation-free Rust, C and Python buffer calls and document SIMD decisions.
Run focused checks only; the factory owns the full gate.
The initial batch test failed because the module is absent; adding four unary wrappers and binding coverage next.
Rust scalar-bit, invalid-element and length checks pass; C exports and generated header are added, with Python buffers next under verification.
C and Python buffer tests pass, including readonly inputs, strides and aliases; fixing lint/type diagnostics and documenting binding coverage before final checks.
Oracle fixture replay and focused Rust tests pass; C executable and Python buffer checks pass. Lint and binding metadata checks are running, without the full gate.
