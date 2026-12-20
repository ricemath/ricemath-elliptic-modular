Read PLAN.md and AGENTS.md; the checkout still has the older release metadata.
Apply only the release packet's listed edits, preserving other version history and code.
Start with the requested README assertion and confirm it fails before updating metadata.
Run the focused Rust test and the repository gate, then review the exact diff.
Confirmed the requested README release assertion fails on the old metadata; applied the listed 0.1.2 edits and all five README tests pass. Running the full gate next.
