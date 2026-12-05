Resolve the retained XLL review findings while preserving the existing UDF implementation and replay coverage.
Read the repository plan and provenance before inspecting the named XLL files.
Add the directly required standard headers, then run the declared gate and fix any remaining in-scope failures.
Keep changes restricted to the authorized XLL files and this required worker record.
The retained xll.c and harness.c already include stddef.h; replay.c still lacked the direct header for size_t. Added that include after starting the focused lint reproduction; next run the complete declared gate.
The complete gate has passed prerequisite, fixture integrity, spec consistency, formatting and Rust clippy checks; C lint is in progress. No additional implementation changes are needed so far.
- 2026-12-05T02:30:37Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-b421282ebb824c6dac4f7aa6e916e9da.md, excel-xll/tests/replay.c.
The first full gate passed Rust std/no_std tests and C smoke checks, then failed because Go staticcheck tried a read-only default cache directory. Rerun with XDG_CACHE_HOME under target/ so the sandbox permits cache writes, without changing gate configuration.
The rerun passed Go staticcheck and golangci-lint with zero issues using the writable cache. The gate continues through binding tests toward the XLL cross-build and Wine replay.
Go race tests passed; the gate is checking cross-platform builds. The source change remains the single direct stddef.h include in replay.c.
Perl tests passed; WebAssembly and MATLAB each replayed 5546 fixture rows with zero differences. Excel checks are running, followed by the XLL build, lint and Wine harness.
The XLL -Werror build, clang-tidy and cppcheck passed. Wine could not create its server directory under the read-only XDG_RUNTIME_DIR; rerun the gate with a private writable target/runtime directory as well as the writable cache.
- 2026-12-05T02:36:10Z launcher: no commit for 60 s; 484 s elapsed. Files changed so far: docs/worker-notes/demand-b421282ebb824c6dac4f7aa6e916e9da.md, excel-xll/tests/replay.c.
The gate rerun with writable cache/runtime directories has passed the Rust, C, Go, Perl, WebAssembly and Python checks again and reached MATLAB/Excel. Awaiting the XLL Wine replay; no new code failures have appeared.
Wine ignores both XDG_RUNTIME_DIR and TMPDIR overrides for its server location and still attempts /run/user/1000/wine, which is read-only. The XLL build and lint pass; checking available local isolation before declaring the Wine execution environment blocked.
Final: added the direct stddef.h include required by replay.c. XLL cross-compilation with -Werror, clang-tidy and cppcheck pass; all preceding gate checks pass. Wine harness execution remains environment-blocked: /run/user/1000/wine is read-only, Wine ignores runtime/temp overrides, and bwrap cannot create an unprivileged namespace. The gate therefore cannot reach GATE GREEN here, and no replayed line count is claimed. No gate or protected source file was changed.
