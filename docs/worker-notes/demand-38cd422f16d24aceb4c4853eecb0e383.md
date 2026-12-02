Refactor tools/oracle/mirror.py to clear the listed lint findings without changing computations.
Read the repository plan and provenance rules first; keep changes within the task's file scope.
Update only the mirror source hash in the fixture manifest under the owner-approved exception.
Check focused lints and fixture equivalence where dependencies are available, then run the project gate.
The existing branch already clears all mirror Ruff findings; fixture verification failed only on its stale source hash. Applied the owner-approved MANIFEST exception using computed SHA-256, with no TSV edits. Optional paired generation is skipped because isolated Python cannot import mpmath; reviewing the existing refactor and running the full gate next.
Focused checks now pass: strict mirror Ruff, fixture hashes, lint standard checker, and workspace Clippy. The full gate has passed C/JavaScript/Python/shell lint stages and is running Rust tests; the MANIFEST diff is exactly one computed source-hash line.
