I will resolve the retained coverage merge conflict and repair the C batch test lint failures.
I will preserve scalar bit equivalence, the existing batch API, and the acceptance criteria.
I will run focused batch and lint checks; the full gate is reserved for factory merge tests.
The current tree already has the C test split into helpers and coverage rows merged without markers; I am verifying those retained repairs and reproducing Refurb directly.
Rust batch tests passed in std and no_std modes (four each); clang-tidy passed. mw-test could not run Cargo because it added --collect-only, so I used the named Cargo test directly. Refurb passes directly; its CLI rejects JSON output, consistent with the unavailable structured report.
C batch execution and both Python backends passed, as did GCC analysis, clang-tidy, cppcheck and Refurb. Bibliography validation found the generated functions page stale after the merge; I regenerated it with its owning generator and am checking the result.
