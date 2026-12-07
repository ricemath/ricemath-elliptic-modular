KEY_TAIL: SVERIF-FIX-R3-1-JACOBI-FRESH-POINTS
TITLE: Elliptic SVERIF recheck 3: fresh points and grids for the jacobi spec (D1.7, D2.7)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 (D1.7, D2.7) and F3 (D3.1). No ignored test turns on. Add fresh points and a per-argument edge grid for the real Jacobi functions. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given fresh points from tools/sverif/fresh_points.py, when `cargo test --offline --test sverif` runs, then each new jacobi test passes in f64 and f32.
2. Given docs/sverif/report.md, when it is read, then D1.7, D2.7 and D3.1 are yes with evidence or SKIPPED with a reason.

KEY_TAIL: SVERIF-FIX-R3-2-EDGE-IDENTITY-GRIDS
TITLE: Elliptic SVERIF recheck 3: run the SKIPPED edge grids and identities of D3 and D4
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 (D3.9, D3.13-D3.18, D4.11-D4.19, D1.8, D1.22-D1.25, D2.22, D2.23). No ignored test turns on. Add tests for implemented functions only. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given tests/sverif.rs, when `cargo test --offline --test sverif` runs, then each new edge or identity test passes in f64 and f32.
2. Given docs/sverif/report.md, when it is read, then each statement named in the TEXT is yes with evidence or SKIPPED with a reason.

KEY_TAIL: SVERIF-FIX-R3-3-BINDING-TESTS
TITLE: Elliptic SVERIF recheck 3: close D5.4, D5.10 and D5.12 for the bindings
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 (D5.4, D5.10, D5.12). No ignored test turns on. Add tests for the STATUS map of kinds 5 to 7 in wasm, the Python error classes, and one shared fresh input crossed through all chains. Files it may change: wasm/tests/replay.mjs, python/tests/test_part1.py, capi/tests/replay.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the wasm tests, when they run, then the status map of kinds 5 to 7 is checked.
2. Given the Python tests, when they run, then each error class is raised for its kind or the report gives the reason it is unreachable.
3. Given docs/sverif/report.md, when it is read, then D5.4, D5.10 and D5.12 are yes with test names or SKIPPED with a reason.

KEY_TAIL: SVERIF-FIX-R3-4-DOCS-AND-AUDITS
TITLE: Elliptic SVERIF recheck 3: close D6.1, D6.2, D6.4, D6.5, D7.2 and D7.4
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 (D6.1, D6.2, D6.4, D6.5, D7.2, D7.4, D7.6). No ignored test turns on. Read the public docs, f32 policy, citations, later lists, assertion tolerances and allocation in src/, with a command and its output each. Files it may change: docs/sverif/report.md, tests/sverif.rs. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given docs/sverif/report.md, when it is read, then each named D6 and D7 statement is yes with a command and its output, or SKIPPED with a reason.
2. Given `cargo test --offline --test sverif`, when it runs, then it passes with no ignored test.
