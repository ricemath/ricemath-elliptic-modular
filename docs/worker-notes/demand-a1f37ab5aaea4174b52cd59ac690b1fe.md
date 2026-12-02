Implement the assigned C99 smoke program and deterministic C API thread test.
Read the plan, provenance, generated header, wrappers and gate before editing.
Verify all exports, layouts, error details and output preservation; add only the requested gate step.
Run focused tests, the deliberate header-layout mutation and the full gate; record counts and timings here.
- 2026-12-02T10:09:38Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-a1f37ab5aaea4174b52cd59ac690b1fe.md.
Confirmed 61 exports and current detail signatures; wrote the C macro suite with layout checks before ABI calls so a bad generated layout fails safely.
Focused thread test passed (64 serial calls, four threads, three rounds, all seven error cases); cargo reported 0.00 seconds. Release smoke build and strict lint checks are next.
C smoke passed 255 checks. Clippy rejected implicit reference-to-pointer conversions in the new thread test; changed these to explicit raw pointers without lint exceptions.
Deliberate mutation i64 -> int32_t in tools/gen_capi.py, followed by header regeneration, made smoke fail with exit 1 on both reduced layouts; generator and header restored byte for byte.
Full gate exited 1 after 8.296 seconds.
First gate stopped at clang-tidy: macro pointer declarations, compound declarations, struct memcmp and macro-loop complexity. Reworked declarations, compared reduced fields individually and compare detail bytes through unsigned-char arrays; no suppression added.
Strict C checks passed; preprocessed smoke calls all 61 exports. Updated smoke passes 267 checks; cc compile plus smoke run adds 1.614 seconds (warm library). The no-cc branch prints the exact SKIPPED line.
Cppcheck requested a const zero array and a loop-local counter; applied both while the gate rerun was starting.
Gate rerun passed C lint including GCC analyzer, ASan/UBSan, clang-tidy and cppcheck, and reached workspace tests. Final smoke now has 267 checks after splitting reduced-output preservation checks by field.
Measured thread test executable wall time: 0.009105 seconds, including process startup (harness reports 0.00s); all 768 concurrent comparisons passed.
Full gate exited 0 after 62.414 seconds.
Activated C lint step costs 7.941 seconds with warm builds; added smoke compile/run time above and thread executable time above give recurring gate overhead, excluding first compilation.
Final timing of added C99 smoke gate step: 0.377 seconds; 267 checks. COMPLETE: full gate exited 0 with GATE GREEN; all 61 exports covered, thread test passed, mutation rejected and restored, no-cc skip verified. Launcher owns commits.
