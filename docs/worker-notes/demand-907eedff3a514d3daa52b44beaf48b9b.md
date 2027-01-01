I will inspect the existing batch implementation and its tests before changing code.
I will check the reported refurb failure and keep changes within the task scope.
I will run focused validation only; the factory runs the full gate.
The existing four-call implementation passes all four Rust batch tests; I am reproducing refurb and checking the C and Python interfaces before making a small fix.
Refurb exits zero on both new Python files; its reported structured-report ValueError is not reproduced. Removed a redundant error guard to reduce wrapper complexity without changing behavior.
Refurb also passes the changed generator and spec checker; ruff lint and formatting pass. Focused metadata checks and no_std batch tests are running, followed by rebuilt C and Python checks.
Rust batch tests pass in std and no_std modes; metadata, generated-header, exact-number, page, and formatting checks pass. The C and Python buffer checks and clippy are now running on the existing implementation plus the simplified error guard.
C batch checks and Python buffer checks pass with ctypes and pyo3 backends; clippy passes and pyright reports 100% type completeness. mw-test is incompatible with Cargo here because it adds --collect-only; direct focused Cargo runs passed instead.
Finished: the redundant Python guard is removed, refurb exits zero on all four changed Python sources, and focused checks pass. The full gate is left to the factory as instructed; its result is not claimed.
