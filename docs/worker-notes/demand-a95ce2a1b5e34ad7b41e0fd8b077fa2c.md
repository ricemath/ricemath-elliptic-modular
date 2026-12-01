Release 0.1 preparation: update only the authorized release documentation and version files.
Read repository scope and provenance before deriving the function table from specs and validation data.
Capture the actual offline package inventory, preserve publish = false, and run the project gate.
Leave source, tests, generators, specifications, and the validation report unchanged.
Specs cover 23 functions; report has 21 entries per type, so tuple rows use component maxima. CodeGraph has no indexed Rust source; inspected the named files directly.
Updated release metadata, README table, changelog and plan status; offline package listing succeeded and includes fixtures, tools, and an existing CI workflow. Rechecking which seed gaps remain before finalizing checklist.
Captured all 78 package entries and documented included fixtures/tools; existing release CI resolves the seed workflow gap, while platform results, MSRV build and timing remain open. Gate is running; next verify release criteria with temporary Rust checks.
Gate exited 0 with GATE GREEN, including the microcontroller build; four temporary Rust Given/When/Then checks passed in 0.04 s. Existing lint-baseline warnings are documented for owner review; protected files remain unchanged.
Complete: seven release files plus required worker notes prepared; final four Rust checks and whitespace check pass, package inventory matches, and offline locked build passes. No source/test/spec/generator changes, publish, push, tag, or git writes performed.
