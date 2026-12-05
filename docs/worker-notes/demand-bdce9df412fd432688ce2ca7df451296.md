I will fix the reported XLL direct-header failures within the assigned checkout.
I will read the repository plan and XLL checks before making the smallest source changes.
I will run the focused XLL validation and tools/gate.sh to check for regressions.
No fixture, dependency, or task-plan changes are intended.
The affected files already included stddef.h after project headers; moved it first to make the standard size_t provider visible before transitive includes. Baseline clang-tidy passed locally; the factory finding was not reproduced with this toolchain.
The full gate is running; prerequisite tests, fixture integrity, specs, formatting, and Rust clippy passed. The focused post-change XLL clang-tidy run is underway.
Post-change focused clang-tidy passed for all three XLL translation units with no errors. The full gate has passed lint checks and is compiling the workspace tests.
The gate passed Rust tests in std and no_std modes, documentation, the microcontroller builds, and C smoke checks; continuing through the language wrappers to the XLL replay.
The gate stopped in Go staticcheck because its default cache was read-only. Rerunning the unchanged gate with XDG_CACHE_HOME inside target so the analyzer can cache results.
The rerun passed Go staticcheck and golangci-lint with zero issues using the writable cache; Go race tests and wrapper checks are next.
Go race tests passed; the gate is now cross-building the Go wrapper. Only the three include-order changes are needed in task source files.
Go cross builds passed; Perl syntax and lint checks passed, and the gate is continuing through wrapper validation.
Perl tests, WebAssembly replay, Python tests, and MATLAB replay passed; Excel checks and the final XLL checks remain in the full gate.
The gate passed all checks through XLL cross-build, clang-tidy, and cppcheck. Wine stopped because /run/user/1000 is read-only; rerunning with XDG_RUNTIME_DIR in target as well as the writable cache.
The gate rerun is in progress with both writable cache and Wine runtime directories; no additional source changes were made.
The final gate rerun continues through MATLAB, Excel, and XLL validation with the writable runtime environment.
All source checks still pass, but Wine still selects the read-only runtime path despite XDG_RUNTIME_DIR. Checking its temporary-directory environment before the final harness attempt.
Final: moved stddef.h before project headers in the three affected C files. Focused clang-tidy and full-gate checks through XLL build/clang-tidy/cppcheck pass. The Wine UDF harness and fixture replay remain unrun because wineserver cannot create its directory under read-only /run/user/1000/wine; TMPDIR and XDG_RUNTIME_DIR overrides did not resolve it. No GATE GREEN was obtained in this sandbox.
