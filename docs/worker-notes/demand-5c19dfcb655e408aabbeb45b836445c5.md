I will resolve the retained number-form coverage failures without changing the task plan or existing API behavior.
First I will read the repository rules and plan, then resolve the coverage report merge conflict.
I will reproduce the focused failures, repair the coverage handling, and run the applicable tests and lint checks.
The full project gate is reserved for the factory as required by this session.
Resolved the coverage report conflict by retaining both the number-form deferrals and the worksheet ABI exclusions. The retained Rust coverage check currently filters only f32 names; I am reproducing that failure before repairing its documented-form handling.
Reproduced all three retained folder-coverage failures. Updated the check to defer f32, ratio and i64 forms only when their plain declaration exists, with regression tests for orphan suffixes and the documented worksheet deferrals.
The language coverage checker and both number-form generators pass. mw-test cannot dispatch these Rust tests (it adds unsupported --collect-only), so the focused Rust tests run directly through cargo with offline, locked and two-job limits.
Lint standard v1 and its self-test pass; the merged language report passes coverage for all 279 functions in 13 languages. Focused root and C API tests are compiling; header-reader generator checks and formatting checks are running independently.
All seven folder-coverage tests pass, including the three reproduced failures and two new regressions. All C API tests pass, including 101 generated form calls, denominator-zero and 2^53+1 edge checks, f32 range rejection, and both fixture replays.
The API-name, number-form, number-form-generator and curve-language checks pass. All six header-reader generators, cargo fmt, ruff and repository lint checks pass; workspace clippy is the last running focused check.
Final: workspace clippy with -D warnings passes, joined files are consistent, and every fixture matches its manifest. The merge conflict is resolved with both sets of coverage reasons retained; focused checks are green. No full gate or whole-workspace test suite was run, as this session reserves those for the factory.
