Implement the Go complete elliptic functions and shared fixture replay helpers.
Read the project plan and Rust definitions, then write failing Go tests before implementation.
Preserve numerical operation order and fixture tolerances; validate with focused tests and the project gate.
Only the three assigned Go files and this required worker record will change.
Reference files read; CodeGraph index contains no source. Next: write failing replay tests and port the Rust arithmetic without tolerance changes.
Tests written first, covering all 11 functions and both types; initial compilation is running before implementation. Shared replay helper preserves O/X formulas and aggregates failures.
- 2026-12-03T03:51:19Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: docs/worker-notes/demand-d902f2abf7f04ecda4f1d88f655f0dca.md, go/complete_test.go, go/replay_test.go.
Base test failed with missing functions, as required. Implemented AGM, Carlson duplication/series, amplitude reduction and Pi functions; next run focused tests.
Initial focused compile exposed a helper-name collision with part 2; renamed the new generic complex replay helper without editing existing files. Port is 942 lines before final checks.
