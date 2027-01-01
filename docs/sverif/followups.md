KEY_TAIL: SVERIF-FIX-R4-1-CORE-API-WITNESSES
TITLE: Elliptic SVERIF recheck 4: Float sealing probe and NoConvergence witness (D1.23, D3.9)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 (D1.23, D3.9). No ignored test turns on. Add a negative compile probe that shows a type outside the crate cannot implement Float, and search the exported functions for an input that returns NoConvergence; if none exists, write the reason in the report. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given tests/sverif.rs, when `cargo test --offline --test sverif` runs, then the Float sealing probe passes in under 5 seconds.
2. Given the exported functions, when the NoConvergence search runs, then a test names a public witness input, or docs/sverif/report.md gives the reason that no witness exists.
3. Given docs/sverif/report.md, when it is read, then D1.23 and D3.9 are yes with evidence or SKIPPED with a reason.

KEY_TAIL: SVERIF-FIX-R4-2-DOC-AND-SOURCE-READS
TITLE: Elliptic SVERIF recheck 4: upstream names, scope and algorithm reads (D1.24, D1.25, D2.23)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 (D1.24, D1.25, D2.23). No ignored test turns on. Classify the upstream names, reconcile the scope with PLAN.md, and audit the algorithm of each exported function from the repository text, with a command and its output each; cite no locator that was not read. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given tests/sverif.rs, when `cargo test --offline --test sverif` runs, then each new audit test passes in under 5 seconds.
2. Given docs/sverif/report.md, when it is read, then D1.24, D1.25 and D2.23 are yes with a command and its output, or SKIPPED with a reason.

KEY_TAIL: SVERIF-FIX-R4-3-BINDING-DOCS-AND-GO-CHAIN
TITLE: Elliptic SVERIF recheck 4: binding docs, examples and the Go fresh chain (D5.12, D6.1, D6.3, D6.4)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 (D5.12 Go chain, D6.1 and D6.4 binding docs, D6.3 C, Node, Go and Python examples). No ignored test turns on. Cross the shared fresh ellipk input through the Go and cgo chain, read the binding docs for domain, units, cutoff, j normalization and errors, and run the binding examples. Files it may change: go/ellipticmodular_test.go, go/cgo/ellipticmodularcgo_test.go, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the Go tests, when `go test ./...` runs in go/, then the shared fresh ellipk input gives the same bits in pure Go, cgo and C.
2. Given the binding docs, when they are read, then docs/sverif/report.md names each disagreement with the Rust docs or states that none was found.
3. Given docs/sverif/report.md, when it is read, then D5.12, D6.1, D6.3 and D6.4 are yes with evidence or SKIPPED with a reason.

KEY_TAIL: SVERIF-FIX-R4-4-OWNER-SCOPE-DECISION
TITLE: Elliptic SVERIF recheck 4: owner scope decision for later modules and later list (F2, F4)
SIZE: m
DEPENDS_ON: none
TEXT: Findings F2 (D1.3, D1.6, D1.9, D1.11, D1.17-D1.21, D2.x, D3.13-D3.18, D4.11-D4.19) and F4. No ignored test turns on. Ask the owner whether the modules that are not exported stay, are exported or are removed, and whether the later list of PLAN.md changes; record the answer in the report. Do not change src/ or PLAN.md in this row. Files it may change: docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the owner answer, when docs/sverif/report.md is read, then F2 and F4 are closed with the decision, or open with the owner question quoted.
2. Given the head, when src/ and PLAN.md are compared with the base, then no line is changed.

## Status of the findings (SVERIF-FIX-OPEN-FINDINGS)

- F3 / D1.23 (Float sealing): repaired. The doctest in `src/float.rs` (`compile_fail`, run by `cargo test --offline --doc float`) shows that a type outside the crate cannot implement `Float`; the compiler names `private::Sealed` as not satisfied. Without the seal the probe would compile and the doctest would fail.
- F3 / D3.9 (NoConvergence witness): cannot be closed as a witness. `agm` is `pub(crate)` and its only failing input (`b = 0`) is rejected earlier by the exported functions with `InvalidInput`; no exported input was found that returns `NoConvergence`. The `agm_values_and_limit` unit test in `src/complete.rs` covers the variant inside the crate.
- F3 / D1.24, D1.25, D2.23 (document and source reads): not closed here. They need reads with commands and outputs that this 40-minute offline run did not do; the next row R4-2 keeps them.
- F3 / D5.12, D6.1, D6.3, D6.4 (Go chain, binding docs, examples): not closed here. They need Go, Node and Python runs that were not done in this run; the next row R4-3 keeps them.
- F3 / D3.13-D3.18, D4.11-D4.19 and F2, F4: cannot be closed in this repository. They need an owner decision on the scope (export or remove the later modules; the later list of PLAN.md). No change to `src/` or `PLAN.md` was made for them.
- New fresh points: none. `python3 -I -c 'import mpmath'` is not available offline, so no value was made by hand.
- `#[ignore]`: `tests/sverif.rs` has none; the two ignored tests elsewhere need the network or only print data, so they do not turn on.
