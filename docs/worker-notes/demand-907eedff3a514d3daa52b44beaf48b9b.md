Implement table-oriented batch calls using the scalar functions as the definition.
Read the plan and binding conventions, then write failing bit-comparison tests first.
Add allocation-free Rust, C and Python buffer calls and document SIMD decisions.
Run focused checks only; the factory owns the full gate.
The initial batch test failed because the module is absent; adding four unary wrappers and binding coverage next.
Rust scalar-bit, invalid-element and length checks pass; C exports and generated header are added, with Python buffers next under verification.
C and Python buffer tests pass, including readonly inputs, strides and aliases; fixing lint/type diagnostics and documenting binding coverage before final checks.
Oracle fixture replay and focused Rust tests pass; C executable and Python buffer checks pass. Lint and binding metadata checks are running, without the full gate.
- 2027-01-01T03:08:25Z launcher: no commit for 60 s; 449 s elapsed. Files changed so far: CHANGELOG.d/batch.md, capi/include/ricemath_elliptic.h, capi/src/lib.rs, capi/tests/batch.c, docs/benchmarks.md, docs/bibliography/functions.d/batch.toml, docs/language-coverage.md, docs/methods/batch.md, docs/worker-notes/demand-907eedff3a514d3daa52b44beaf48b9b.md, python/pyo3/src/keep.rs, python/pyrmathellipticmodular/__init__.py, python/pyrmathellipticmodular/__init__.pyi.
Focused C regressions exposed required per-export documentation; adding the four sections and runnable examples, plus number-form index entries.
All scalar regressions pass. Correcting C documentation layout for its parser and ensuring Python raises the active backend error class; native ctypes double buffers are covered too.
C documentation tests, all selected scalar regressions and Rust no_std batch replay pass. Final checks cover pyo3 exports and backend exception identity; the full gate stays with the factory.
The pyo3 release build passed. Finishing native-backend buffer checks and the final type annotation correction; no scalar algorithms or fixtures changed.
