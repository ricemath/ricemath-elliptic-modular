I will inspect the repository rules and the XLL gate configuration, then reproduce the reported include-cleaner errors.
I will limit implementation changes to the XLL task paths and preserve the authorized branch and existing plan.
I will correct direct standard-header ownership without changing the XLL API or generated fixtures.
I will run focused XLL checks and the declared project gate, and record any environment limits.
The three files already include stddef.h first; I am reproducing the Windows-target lint and checking header order while the full gate runs.
Local LLVM 21 accepts the original includes, unlike the reported gate. An AST declaration check locates size_t in MinGW corecrt.h; I am testing explicit inclusion of that provider in all three C files.
Direct corecrt.h includes trigger unused-header errors on LLVM 21. I moved the exported provider into the shared Windows ABI header so old and new include-cleaner versions can use their respective providers; no lint is disabled.
The first gate stopped on the sandbox's read-only staticcheck cache; the retry uses XDG_CACHE_HOME under target/cache.
The complete XLL clang-tidy check passes with the shared exported corecrt.h provider. The cache-adjusted gate has passed Rust/C checks and Go lint; focused XLL cross-build and Wine replay are starting.
Final source scope is two added lines in excel-xll/src/xll_abi.h; the trial C-file edits were reverted. I am waiting for the focused Windows build/replay and the remaining full-gate checks.
The Windows cross-build passed all strict compiler flags. Go race tests and benchmarks passed in the full gate; cross-platform Go builds are in progress. Diff whitespace checks pass.
XLL compiler, clang-tidy, and cppcheck all pass. Wine could not create its default runtime directory on the read-only filesystem; I am retrying with XDG_RUNTIME_DIR in target/runtime. Perl, wasm replay, and Python tests passed in the full gate.
Wine still attempts its fixed /run/user/1000/wine directory even with XDG_RUNTIME_DIR changed or unset, so runtime replay is blocked by the sandbox. All other full-gate stages through MATLAB, Excel, and XLL build/lint have passed; no unrelated source changes are needed.
Completed the two-line ABI-header fix and verified clean whitespace, strict Windows compilation, clang-tidy, and cppcheck. The full gate passes every stage before Wine; only excel-xll/tests/harness.c and replay.c execution remains unverified because the sandbox blocks Wine's runtime directory, so GATE GREEN was not reached.
