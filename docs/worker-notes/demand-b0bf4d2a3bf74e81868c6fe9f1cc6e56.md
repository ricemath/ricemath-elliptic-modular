Continue the existing Ada crate implementation and preserve its acceptance criteria.
Read the repository plan and rules before changes.
Reproduce and fix the retained gnatformat failures, then run tools/gate.sh.
Keep generated build output outside ada/ and record validation evidence.
Reproduced both retained gnatformat failures and applied the formatter to the Ada spec and body; now checking the strict build and AUnit harness.
The focused build exposed pre-existing AUnit accessibility errors and an invisible status operator. Moved test support to library level and use simple test cases to preserve both numeric instances without invalid callbacks.
Strict Ada build and formatter now pass. Both AUnit numeric cases pass (version, all four error texts, and public constants); the full gate is still running.
GNATprove rejected the standard bounded-string instantiation with warnings as errors. Replaced it with fixed-capacity SPARK text storage; added empty, maximum-length, and nondefault string-bound checks to both numeric test cases.
Ada 2022 aggregate warnings fixed; strict AUnit rebuild and both test cases pass with the new boundary assertions. The full gate is progressing through the existing Rust/C checks; SPARK proof is still running.
Confirmed the Ada gate block with all Ada tools absent: exactly five expected SKIPPED lines and exit 0. The strict build and AUnit tests pass; optional formatting of the test project could not resolve aunit.gpr, so no test formatting was applied.
The first full gate stopped at Go staticcheck because its default cache is read-only. Rerun the unchanged gate with XDG and Go lint caches under target/. Added the text-length postcondition to make message concatenation bounds explicit for SPARK.
GNATprove now reports all 33 checks proved. Both AUnit instances pass after a strict rebuild. The full gate is rerunning with writable caches; no build artifacts appeared under ada/.
The rerun passed Rust, C, and Go lint and tests with writable caches. It is now checking Go cross builds before the Ada gate steps.
The gate reached Go's isolated archive check, but the environment git shim corrupts binary archive output. Reproduced the failure and confirmed /usr/bin/git produces a valid archive. Rerun the unchanged gate with the system Git and writable lint caches.
- 2026-12-14T22:12:53Z launcher: no commit for 60 s; 516 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, ada/src/ricemath_elliptic_modular.adb, ada/src/ricemath_elliptic_modular.ads, ada/tests/test_runner.adb, ada/tests/test_support.adb, ada/tests/test_support.ads, docs/perl.md, docs/worker-notes/demand-b0bf4d2a3bf74e81868c6fe9f1cc6e56.md, perl/t/00-dist.t.
The full gate passed Ada build, format, and all 33 SPARK checks, but skipped installed AUnit because its standalone project probe failed. Changed the probe to the actual test project, which resolves AUnit and succeeds on this host.
The corrected Ada gate block runs both AUnit cases and proves all 33 checks. Restart the full gate against the final script: the prior run read a changed script mid-run and stopped on a truncated shell command. No further gate edits while it runs.
The final full gate has passed Ada build, formatter, all 33 SPARK proofs, and both AUnit cases. gnatcheck is absent and prints its required SKIPPED line. Remaining checks cover the other language packages.
The final gate passed Perl and WebAssembly checks and all 183 Python package tests. It built the wheel and is continuing through packaging and remaining bindings.
Wheel installation tests passed. MATLAB/Octave replayed 5560 rows with no differences; the gate has reached Excel checks.
All 21 Excel Node tests passed. The gate is now linting the XLL cross build; no further source changes are needed.
XLL compilation and lint passed. Wine could not create its server directory under read-only /run/user/1000. Rerun the final gate with XDG_RUNTIME_DIR in target/ as well as writable lint caches and system Git.
Wine ignores the runtime-directory override and still needs read-only /run/user/1000/wine. This is an environment block after all preceding checks passed. Checking for an existing local isolation tool without changing protected paths.
The local isolation fallback is unavailable: the kernel denies user namespaces. Do not change protected runtime paths or weaken the gate. Ada implementation and tests are complete; the full-gate Wine harness needs a writable host runtime directory.
Final diff whitespace checks pass, and Ada has no untracked generated files. The repeated gate is through Python again; it will confirm the known Wine runtime limitation at the final step.
The final rerun again passed wheel installation tests and is finishing MATLAB and Excel before the known Wine host restriction. Source files remain unchanged during validation.
The final rerun passed MATLAB replay and all 21 Excel tests and has reached XLL lint. Waiting for its final Wine result; no source changes remain.
Finished: corrected Ada formatting, repaired the AUnit harness and discovery, and proved all 33 SPARK checks with fixed-capacity text storage. Both numeric AUnit cases and boundary checks pass. Final full gate exits 1 only at the XLL Wine harness because /run/user/1000/wine is read-only; it cannot print GATE GREEN on this host. gnatcheck is absent and correctly skipped. No generated files are under ada/; whitespace checks pass. No publish, push, or Git write was performed.
