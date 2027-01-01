I will preserve the existing batch implementation and repair retained review findings.
I will resolve the coverage merge conflict using the required generated-file workflow.
I will simplify the C batch tests without weakening bitwise or error checks.
I will run focused checks for changed files; the full gate is reserved for factory validation.
The inherited tree has no conflict markers; coverage retains batch and Excel exception rows. C batch clang-tidy passes; the reported refactor is already present. Focused Rust tests started via mw-test; next check C execution and Python lint.
Rust batch tests pass (4 tests, 0.09 s); mw-test needed --full because affected selection incorrectly added --collect-only to cargo. C batch runs successfully and passes gcc analyzer, clang-tidy and cppcheck. Refurb 2.3.1 exits 0 on the task's Python files; ctypes buffers pass. Checking no_std, clippy and the pyo3 backend next.
No_std batch tests, clippy, ruff check/format, C generator verification, specification checks, exact-number checks, bibliography and language coverage all pass. The inherited implementation needs no source edits; checking the full C lint step and pyo3 buffers before closing.
Final: all C lint v1 commands pass, including all five C files, C/C++ header checks and sanitized smoke (437 checks). Python buffers pass for both ctypes and pyo3; refurb passes again. No source changes or unresolved conflict markers remain. The full gate was not run, as required; factory validation remains responsible for GATE GREEN.
