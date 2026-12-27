I will inspect the release workflows, gate, and Python packaging checks to find wheel build and upload paths.
I will add licence staging and archive validation, wire both into wheel jobs, and add a focused workflow regression test.
I will run only checks for changed files because full gate exceeds available session budget.
The wheel workflow has Linux container, native macOS/Windows, and free-threaded build steps; no platform-wheels file exists.
The CI template compares only wheel matrix and env, so workflow body changes need no pinned-copy edit.
Added root-based staging and dist-info archive validation; wired Linux, native, free-threaded, and gate wheel builds.
Added packaging tests for workflow omission rejection and CRLF-normalized wheel content; now running focused checks.
Focused pytest passed (4 tests) and workflow prerequisite Node suite passed (96 tests).
Ruff found style issues in the new checker and test; I am correcting those before final focused rerun.
Final focused pytest passed (4 tests), Ruff check and format passed, shell syntax passed, and diff check passed.
Full tools/gate.sh stayed unrun because session budget explicitly excludes its roughly 20-minute run; focused gate prerequisite Node tests passed.
Work complete: staging and wheel archive checks cover all three wheel builds, and licence test rejects changed content.
