Migrate language gaps to independent language files without changing gap membership.
Inspect checker and existing Rust parity tests, then add failing regression coverage.
Verify strict parsing, shrinking writes, unchanged files, and conflict-free independent edits.
Run focused checks only; the factory owns the full gate in this run.
Added temporary-tree regression cases to the existing checker self-test; checking expected failure before implementation.
Regression failed before implementation as expected. Migrated 1219 gap pairs into 13 files with exact set equality; implemented strict reads and shrinking writes.
Focused coverage and new self-tests passed. Lint found test complexity and formatting issues; split helpers and strengthened partial-removal, sorted/duplicate rejection, and byte-preservation cases.
Strict lint and focused self-test now pass. Added source-backed detection to the removal case; preparing the C export check and final migration/idempotence checks.
Final verification: focused gate step 55 (self-test, coverage, C exports), strict Ruff check/format, parts check, lint policy, page check, user-text check, and diff whitespace check passed.
COMPLETE: preserved all 1,219 base gap pairs across 13 files; unchanged --write preserves bytes and modification times. Full gate remains for factory execution as required.
