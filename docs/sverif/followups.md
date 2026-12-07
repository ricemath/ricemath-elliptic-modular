KEY_TAIL: SVERIF-FIX-R2-1-EDGE-AND-IDENTITY-GRIDS
TITLE: Elliptic SVERIF recheck fix 1: run the SKIPPED edge grids and identity checks of D3 and D4
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 (D3.1-D3.4, D3.7, D3.9, D3.12, D4.1-D4.5, D4.8, D4.10, D4.20). No ignored test turns on. Add tests for the implemented functions only (ellipk, ellipe, nome, parameter_from_nome, jacobi, eta, modular). Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given tests/sverif.rs, when `cargo test --offline --test sverif` runs, then each new edge or identity test passes in f64 and f32.
2. Given docs/sverif/report.md, when it is read, then each statement named in the TEXT is yes with evidence or SKIPPED with a reason.

KEY_TAIL: SVERIF-FIX-R2-2-BINDING-READ
TITLE: Elliptic SVERIF recheck fix 2: read the binding tests for D5 and record the result
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 (D5.1-D5.12). Read capi/tests/, wasm/, go/ and python/tests/ and record per binding which function and error kind has a test. Files it may change: capi/tests/replay.rs, capi/tests/smoke.c, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each binding on the base, when its test files are read, then each D5 statement is marked yes with the test name or SKIPPED with a reason.
2. Given a function or error kind without a test, when the row ends, then a test for it passes in the gate.

KEY_TAIL: SVERIF-FIX-R2-3-DOCS-AND-AUDITS
TITLE: Elliptic SVERIF recheck fix 3: check D6 documentation and D7 audit statements
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 (D6.1-D6.5, D7.1-D7.6). Check the public docs, examples, citations, fixture provenance, ignored-test inventory and no_std build with a command and its output each. Files it may change: docs/sverif/report.md, tests/sverif.rs. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given docs/sverif/report.md, when it is read, then each D6 and D7 statement is yes with a command and its output, or SKIPPED with a reason.
2. Given `cargo test --offline --test sverif`, when it runs, then it passes with no ignored test.

KEY_TAIL: SVERIF-FIX-R2-4-MISSING-MODULES
TITLE: Elliptic SVERIF recheck fix 4: report the specs that have no source module
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 (D1.3, D1.6, D1.7, D1.9, D1.11, D1.17-D1.21, D2.3, D2.6, D2.9, D2.11, D2.17-D2.21). The code is absent. Ask the owner whether these specs are in the release scope, then mark each statement n/a or write the implementation rows. Files it may change: docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given PLAN.md and the specs, when the report is read, then each statement of F2 has a result with the PLAN.md line that fixes its scope.
2. Given a spec in scope with no source module, when the row ends, then the report names it as an open finding with grade B or lower.
