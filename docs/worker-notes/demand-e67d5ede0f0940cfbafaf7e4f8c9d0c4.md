Continue the existing batch implementation and preserve its acceptance criteria.
Resolve the retained language coverage merge conflict using the repository's generated-file rules.
Refactor C batch tests to pass the existing lint checks without exceptions or weaker checks.
Run focused batch tests and relevant gate steps; the full gate belongs to the factory.
Reproduced C lint failures; split batch cases into helpers and use copied integer bits; retained both sides of coverage conflict. Next run strict C checks and batch tests.
clang-tidy now passes; GCC strict compilation passes. cppcheck flagged the empty input array as uninitialized; initialized storage and rerun. Coverage checker and merge self-tests pass.
Strict C checks pass after initialization fix; Rust batch tests pass 4/4 with std and no_std (each under 0.1 s). mw-test failed on Rust collection, so used focused cargo commands. C release build succeeds; run C/Python buffers next.
C batch executable and Python ctypes buffer tests pass; C export coverage passes for 215 functions. The optional pyo3 backend is building so the exact batch gate step can be checked with both Python backends.
Sanitized C batch executable passes; PyO3 release build succeeds. Coverage conflict checks confirm all batch rows plus base exceptions retained. Running only tools/gate.d/54-batch.sh, not the whole gate.
Complete: refactored C batch tests without lint exceptions and resolved coverage conflict preserving both sides. Dedicated batch gate step passes (Rust 4/4, C, ctypes, PyO3); no_std Rust 4/4, strict GCC, clang-tidy, cppcheck, ASan/UBSan, language coverage/self-test/exports and diff checks pass. Full gate intentionally left to factory per session instructions.
