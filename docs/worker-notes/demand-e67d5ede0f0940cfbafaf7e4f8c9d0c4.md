I will resolve the retained coverage merge conflict and repair the C batch test lint failures.
I will preserve scalar bit equivalence, the existing batch API, and the acceptance criteria.
I will run focused batch and lint checks; the full gate is reserved for factory merge tests.
The current tree already has the C test split into helpers and coverage rows merged without markers; I am verifying those retained repairs and reproducing Refurb directly.
Rust batch tests passed in std and no_std modes (four each); clang-tidy passed. mw-test could not run Cargo because it added --collect-only, so I used the named Cargo test directly. Refurb passes directly; its CLI rejects JSON output, consistent with the unavailable structured report.
C batch execution and both Python backends passed, as did GCC analysis, clang-tidy, cppcheck and Refurb. Bibliography validation found the generated functions page stale after the merge; I regenerated it with its owning generator and am checking the result.
The bibliography generator refreshed docs/pages/functions.md while preserving the merged Perl API note. Bibliography, C header generation, language coverage and export checks pass; both Rust batch modes and Clippy pass. No lint exception or check was weakened.
Finished: documentation coverage and link tests pass (five passed, one offline network test ignored), all focused checks pass, and git diff --check is clean. The full gate remains for factory merge tests as required by this session; no source or lint configuration change was needed for the retained findings.
