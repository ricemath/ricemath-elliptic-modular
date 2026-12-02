Implement the complex and modular C exports in capi/src/lib.rs within the assigned scope.
Read the plan, provenance rules, existing C boundary, and core signatures before edits.
Write boundary tests first, then add conversions and exports with caller-owned error details.
Run focused C API tests and tools/gate.sh; keep the file and line limits in view.
- 2026-12-02T08:37:36Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: docs/worker-notes/demand-f7fc6eb204f848a98a1bd0a3f6c5fc23.md.
Added both-precision tests for bit parity, exact values, errors/details, unchanged outputs, null pointers, and layouts; the base fails because the complex C types and exports are absent. Implementing the boundary conversions and macro shapes next.
Implemented the three C structs, From conversions, 18 direct export pairs, automorphy-factor pair, and constants. Focused tests pass (16 total); removed float inference warnings and strengthened success tests with marker outputs. Running the full gate next.
The full gate passed formatting, Clippy, lint checks, workspace tests, and validation-report comparison; no lint baseline exception was needed. Verified 27 direct lines plus one automorphy line and 366 added C API lines; waiting for no_std and documentation checks to finish.
Completed: tools/gate.sh exited 0 with GATE GREEN, including no_std host tests and warning-free docs. The installed thumbv7em-none-eabihf target also built successfully. All requested code and tests are written; no baseline edits, source formulas, or extra exports were needed.
