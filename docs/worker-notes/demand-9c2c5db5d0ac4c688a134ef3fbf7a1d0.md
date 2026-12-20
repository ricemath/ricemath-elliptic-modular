Read PLAN.md and AGENTS.md; the checkout still has the older release metadata.
Apply only the release packet's listed edits, preserving other version history and code.
Start with the requested README assertion and confirm it fails before updating metadata.
Run the focused Rust test and the repository gate, then review the exact diff.
Confirmed the requested README release assertion fails on the old metadata; applied the listed 0.1.2 edits and all five README tests pass. Running the full gate next.
Gate passed prerequisites, metadata checks, fixture/spec/page checks, formatting and workspace clippy, then failed because python/pyo3/Cargo.lock still pins both local packages to 0.1.1. That file is outside the explicit edit list; keep it unchanged and request an owner scope decision. Running workspace tests for additional validation.
