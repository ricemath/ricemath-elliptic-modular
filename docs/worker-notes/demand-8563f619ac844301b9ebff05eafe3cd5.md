Check the existing package-test gate step and reproduce its failure.
Fix package isolation without weakening repository checks.
Run focused package tests, formatting, clippy and page checks; leave the whole gate to merge tests.
Existing gate already invokes tools/package_test/run.sh; reproducing that focused step to find the missing evidence.
Reproduced the package failure: zero tests reported because the runner filters diagnostics. Changed the filter to retain all output; rerunning for the root cause.
The runner now preserves diagnostics. Checking compiler launcher resolution under the restricted PATH before adding regression coverage.
Unpacked tests are now executing; the first zero-test exit was not reproducible. Adding a focused regression for diagnostic preservation and nonzero failure propagation instead of claiming the full gate passed.
Page checks and fmt passed. mw-test needed --full to avoid unsupported Cargo collection options; the new report regression is now running before its implementation.
Regression failed before report.awk existed, then passed all three package-isolation tests in 0.06 s. Clippy, fmt and page checks passed. Final isolated default/no-default package run is in progress.
Final runner uses a fresh temporary target directory, removing the shared-target cleanup that suppressed errors. Package exclusions remain intact; no library, fixture or mathematical changes.
Shell syntax and diff whitespace checks passed; shellcheck is unavailable. Waiting for both isolated package feature modes, with all diagnostics retained.
Final package run continues without failures. All focused repository checks passed; the full GATE GREEN criterion remains for merge tests by instruction.
Earlier diagnostic-preserving package run completed successfully: 1003 tests across default and no-default features. Final runner with fresh build artifacts and the added regression is still running.
The final package default-feature tests and doctests passed; its no-default-feature run is next. No further source changes are needed.
Final default-feature package run passed; no-default-feature tests have reached uncertainty checks with no failures. Keeping the whole gate deferred to merge tests.
