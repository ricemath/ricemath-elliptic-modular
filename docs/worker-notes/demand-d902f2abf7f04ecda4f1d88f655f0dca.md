Implement the Go complete elliptic functions and shared fixture replay helpers.
Read the project plan and Rust definitions, then write failing Go tests before implementation.
Preserve numerical operation order and fixture tolerances; validate with focused tests and the project gate.
Only the three assigned Go files and this required worker record will change.
Reference files read; CodeGraph index contains no source. Next: write failing replay tests and port the Rust arithmetic without tolerance changes.
Tests written first, covering all 11 functions and both types; initial compilation is running before implementation. Shared replay helper preserves O/X formulas and aggregates failures.
- 2026-12-03T03:51:19Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: docs/worker-notes/demand-d902f2abf7f04ecda4f1d88f655f0dca.md, go/complete_test.go, go/replay_test.go.
Base test failed with missing functions, as required. Implemented AGM, Carlson duplication/series, amplitude reduction and Pi functions; next run focused tests.
Initial focused compile exposed a helper-name collision with part 2; renamed the new generic complex replay helper without editing existing files. Port is 942 lines before final checks.
Numerical replays and all properties meet original bounds. Fixture files contain 336 incomplete and 76 third-kind rows per type, versus packet counts 335/75; assertions now cover actual counts without altering fixtures.
Required mutation experiment: Ellipk output multiplied by 1+2^-40; TestCompleteReplay failed with one aggregated failed rows message for 24 float64 value rows. Mutation restored immediately. Include this result in the launcher commit message.
Mutation experiment completed and restored: 24 float64 value rows rejected, with 41 O/X failures aggregated. Full gate and Go lint now running.
Go lint found style issues and the need to split replayData; fixed them without changing tolerance formulas. Added direct coverage of complex replay, including imaginary errors and NaN rejection.
Focused race tests pass. Audited explicit rounding of products feeding sums and restored Rust minimum successful-row checks; added exact error-row counts for incomplete/third-kind tables.
Full gate reached Go lint, then staticcheck could not write its default cache outside the sandbox. Rerunning the unchanged gate with writable temporary cache directories. Final arithmetic audit preserved left-associated series coefficient updates and Rust NaN handling in worst-error reports.
Gate rerun has passed Rust, C, formatting and Go build/vet; Go lint is in progress with writable caches. Reviewing the remaining shared reduction-replay helper for later Go rows.
Added the remaining Rust replay_reduce helper through a private test adapter, preserving determinant/domain/Mobius/exact-row rules without introducing the later public reduction API. Added rejection coverage for both types.
Final Go lint reports zero issues. Added code totals 1098 lines across the three Go files; all new test bodies run well below one second, with race-detector process overhead about one second. Gate has passed race tests and is finishing cross builds.
Complete: tools/gate.sh exited 0 and ended GATE GREEN with temporary lint caches; final go test -race -count=1 ./... passed. All 11 APIs, replay helpers including reduction, property/input tests and mutation experiment are done. No git write, push, publication or fixture edit was performed.
