Continue the retained Ada crate implementation and preserve its acceptance criteria.
Inspect the repository plan and existing Ada gate before changing code.
Resolve the formatting failure and reduce the counted file set to six.
Run focused Ada checks and the declared project gate; record actual results.
Consolidated AUnit support into the runner to reduce the Ada count from seven to six; direct test build lacked the gate environment, so its old executable is not fresh validation. Next run the declared gate.
Fresh AUnit compilation with the installed AUnit project path passed both Float and Long_Float tests. Explicit formatting passed for all three Ada source files. The full gate is running.
The gate passed Rust and C checks, then staticcheck failed because its cache outside the checkout is read-only. Rerun with XDG_CACHE_HOME under target and the installed AUnit project path; no source workaround is needed.
Verified the missing-gprbuild branch prints exactly five SKIPPED lines and exits zero. Verified the Ada tree has six counted files. The consolidated tests and all Ada gate checks available on this host pass.
Focused Ada gate passed: GNATformat clean, GNATprove proved all 33 checks, AUnit 2/2 passed; gnatcheck is unavailable and printed its required SKIPPED line. Full gate has passed Go lint and tests after the cache correction.
The second full gate stopped at the existing Go git-archive/tar pipeline with invalid archive data. A standalone archive is valid; checking pipeline reproducibility before rerunning the gate. Ada checks remain green.
The launcher git shim corrupts archive output only through a pipe; the installed /usr/bin/git archive pipeline succeeds. Rerunning the unchanged Go gate with /usr/bin earlier on PATH and writable tool caches.
- 2026-12-14T22:28:12Z launcher: no commit for 60 s; 303 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, ada/src/ricemath_elliptic_modular.adb, ada/src/ricemath_elliptic_modular.ads, ada/tests/test_runner.adb, docs/perl.md, docs/worker-notes/demand-b0bf4d2a3bf74e81868c6fe9f1cc6e56.md, perl/t/00-dist.t, tools/gate.sh.
- 2026-12-14T22:29:12Z launcher: no commit for 60 s; 364 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, ada/src/ricemath_elliptic_modular.adb, ada/src/ricemath_elliptic_modular.ads, ada/tests/test_runner.adb, docs/perl.md, docs/worker-notes/demand-b0bf4d2a3bf74e81868c6fe9f1cc6e56.md, perl/t/00-dist.t, tools/gate.sh.
The gate passed Ada and continued through later ports, but /usr/bin-first PATH selected a Node build without TypeScript support. Retain the original tool PATH and select only system Git through a target/gate-bin symlink; rerun without source changes.
Confirmed the Ada tree contains only its seven intended files (six counted units), with no generated build artifacts. Final gate rerun uses original Node and system Git; waiting for completion.
Final gate rerun passed Go standalone archive, Ada formatting, 33 SPARK proof checks and both AUnit tests. It is now checking later language ports; no further changes planned.
Full gate passed Perl, WebAssembly and Python checks and reached MATLAB validation. Ada remains clean and within its file budget; waiting for the final gate result.
- 2026-12-14T22:33:45Z launcher: no commit for 60 s; 636 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, ada/src/ricemath_elliptic_modular.adb, ada/src/ricemath_elliptic_modular.ads, ada/tests/test_runner.adb, docs/perl.md, docs/worker-notes/demand-b0bf4d2a3bf74e81868c6fe9f1cc6e56.md, perl/t/00-dist.t, tools/gate.sh.
Final gate passed MATLAB and all 21 Excel tests, then Wine failed to create its runtime directory under read-only /run/user/1000. Rerun with a writable runtime directory; no library failure was found.
The final rerun now uses a private target/runtime for Wine, with its existing prefix already under target/xll. Early lint and compilation checks pass; all source changes are complete.
