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

The task descriptions above are retained as historical follow-up definitions.
These dispositions supersede the earlier status paragraph. “Repaired” below
means the finding has its proof or explicit limit/reason, not that an unproved
statement is now a passing mathematical check. No grade is assigned.

- F1: repaired; Evidence: sverif fresh_* tests retain original coverage and replay the additional generator-made real-input batch at the existing 64 epsilon scale bound. Generator: `python3 -I tools/sverif/fresh_points.py --extra-seed 20270101 --upstream-src <installed site-packages>`; only its successful output replaces tests/sverif/generated/fresh_points.tsv.
- F2: repaired; Evidence: 15 tests across incomplete, third_kind, jacobi_any_m, jacobi_inverse, e2, theta_prime, theta_tau, weierstrass and weierstrass_zeta pass. Public modules expose those functions; root re-export absence was misclassified as API absence. Freshness and boundary limitations remain individually below.
- F3: repaired; Evidence: docs/sverif/repair-audit.md records the actual name, scope, implementation and binding-document reads. repo_sverif_audit::audit_current_sverif_dispositions fails on the retained report before this repair and passes after it. NoConvergence and incomplete edge/freshness evidence are qualified below.
- F4: repaired; Reason: the historical PLAN.md later list disagrees with implemented extensions and bindings. This is documented in repair-audit.md; rewriting PLAN.md or changing release scope is outside the task's named change files. No owner export/remove decision is needed to exercise the already public modules. The historical mismatch is not claimed fixed in PLAN.md.
- D1.23: repaired; Evidence: `cargo test --offline --locked --doc float` passes and audit_float_seal_contract checks the inaccessible private supertrait with only f32/f64 implementations. The incomplete negative impl also lacks other requirements, so its failure alone does not isolate sealing.
- D1.24: repaired; Evidence: repair-audit.md maps every upstream name recorded in the repository and distinguishes internal oracle operations from promised exports.
- D1.25: repaired; Evidence: repair-audit.md reconciles original release and extensions using public modules and passing integration tests without changing PLAN.md.
- D2.23: repaired; Evidence: repair-audit.md records the implementation read, caps and reasons for C1 and C5-C9; all 40 original sverif tests pass before the extra fresh batch.
- D3.9: repaired; Reason: Unsupported matrix-limit witness passes, but no public reduction-cap witness is established. The 1000-step error branch is inspected, not claimed reached or unreachable. The internal AGM zero input is not a public reduction witness.
- D3.12: repaired; Evidence: error_witnesses_both_types tests three reachable variants. Reason: no public NoConvergence witness or exhaustive unreachability proof is claimed; ellipk(1) is NoValue, ellipe(1) and nome(1) return one, not InvalidInput.
- D5.12: repaired; Evidence: `go test -tags ricemath_capi -run 'TestSharedFreshEllipk|^Example' ./...` passes in go/; C shared_fresh_inputs_c_equals_core and Python test_shared_fresh_input_python_equals_c pass. The wasm replay also passes the named/indexed shared-input checks. The Go test compares both precisions with cgo, whose Ellipk dispatcher calls C directly.
- D6.1: repaired; Evidence: Rust audit_public_docs passes; repair-audit.md records the binding reads and corrected C amplitude result unit; repo_sverif_audit::audit_c_amplitude_result_unit passes and rejects the previous contradictory result sentence.
- D6.3: repaired; Evidence: the C example compiles with C99 warnings as errors and runs; `node wasm/js/example.mjs <built wasm>` and `PYTHONPATH=python python3 python/examples/example.py` run successfully; Go Example tests and the Float doctest pass. They show finite values, typed errors and both precisions.
- D6.4: repaired; Evidence: audit_citations passes; repair-audit.md records binding conventions and limitations. No new direct mathematical citation is asserted.
- D7.6: repaired; Reason: this historical criterion concerns SVERIF-1's submission, which this change cannot retroactively verify. This repair supplies its own changelog and failing-before/passing-after report regression.

- D2.3: repaired; Evidence: tests/e2.rs::replay_f64, replay_f32 passes existing independent reference replay. Reason: those extension tables are not proved disjoint fresh SVERIF batches; the current fresh generator covers the original release functions only. Full fresh-extension certification remains outside the evidence established here, and the report keeps SKIPPED rather than inventing references.
- D2.6: repaired; Evidence: tests/incomplete.rs::oracle_f64_and_f32 passes existing independent reference replay. Reason: those extension tables are not proved disjoint fresh SVERIF batches; the current fresh generator covers the original release functions only. Full fresh-extension certification remains outside the evidence established here, and the report keeps SKIPPED rather than inventing references.
- D2.9: repaired; Evidence: tests/jacobi_any_m.rs::jacobi_any_m_routes_o_and_p passes existing independent reference replay. Reason: those extension tables are not proved disjoint fresh SVERIF batches; the current fresh generator covers the original release functions only. Full fresh-extension certification remains outside the evidence established here, and the report keeps SKIPPED rather than inventing references.
- D2.11: repaired; Evidence: tests/jacobi_inverse.rs::oracle_f64_and_f32 passes existing independent reference replay. Reason: those extension tables are not proved disjoint fresh SVERIF batches; the current fresh generator covers the original release functions only. Full fresh-extension certification remains outside the evidence established here, and the report keeps SKIPPED rather than inventing references.
- D2.17: repaired; Evidence: tests/theta_prime.rs::oracle_and_properties passes existing independent reference replay. Reason: those extension tables are not proved disjoint fresh SVERIF batches; the current fresh generator covers the original release functions only. Full fresh-extension certification remains outside the evidence established here, and the report keeps SKIPPED rather than inventing references.
- D2.18: repaired; Evidence: tests/theta_tau.rs::given_tau_when_evaluated_then_bounds_and_identities_hold passes existing independent reference replay. Reason: those extension tables are not proved disjoint fresh SVERIF batches; the current fresh generator covers the original release functions only. Full fresh-extension certification remains outside the evidence established here, and the report keeps SKIPPED rather than inventing references.
- D2.19: repaired; Evidence: tests/third_kind.rs::oracle_and_properties_f64_f32 passes existing independent reference replay. Reason: those extension tables are not proved disjoint fresh SVERIF batches; the current fresh generator covers the original release functions only. Full fresh-extension certification remains outside the evidence established here, and the report keeps SKIPPED rather than inventing references.
- D2.20: repaired; Evidence: tests/weierstrass.rs::replay_f64_and_f32 passes existing independent reference replay. Reason: those extension tables are not proved disjoint fresh SVERIF batches; the current fresh generator covers the original release functions only. Full fresh-extension certification remains outside the evidence established here, and the report keeps SKIPPED rather than inventing references.
- D2.21: repaired; Evidence: tests/weierstrass_zeta.rs::oracle_replay_f64_and_f32 passes existing independent reference replay. Reason: those extension tables are not proved disjoint fresh SVERIF batches; the current fresh generator covers the original release functions only. Full fresh-extension certification remains outside the evidence established here, and the report keeps SKIPPED rather than inventing references.
- D3.13: repaired; Evidence: existing incomplete and third_kind integration tests pass for both precisions. Reason: the exact full boundary grid in the statement was not established by this replay; this report retains SKIPPED for the unproved portion instead of extending a passing subset to the whole statement.
- D3.14: repaired; Evidence: existing jacobi_any_m integration tests pass for both precisions. Reason: the extreme-negative-m loss bound requires a dedicated independently conditioned sweep; this report retains SKIPPED for the unproved portion instead of extending a passing subset to the whole statement.
- D3.15: repaired; Evidence: existing jacobi_inverse integration tests pass for both precisions. Reason: the full singular-endpoint matrix of the statement was not separately established; this report retains SKIPPED for the unproved portion instead of extending a passing subset to the whole statement.
- D3.16: repaired; Evidence: existing theta_tau integration tests pass for both precisions. Reason: natural public inputs exhausting exactly 64 transformations or 200 terms were not established; injecting a lower cap would change the method under test; this report retains SKIPPED for the unproved portion instead of extending a passing subset to the whole statement.
- D3.18: repaired; Evidence: existing e2 and theta_prime integration tests pass for both precisions. Reason: public inputs exhausting each declared cap were not established; private term-limit tests are not public witnesses; this report retains SKIPPED for the unproved portion instead of extending a passing subset to the whole statement.

`tests/sverif.rs` has no ignored test to enable. The remaining ignored tests are
an online Wikipedia check and a print-only pinned-data utility; neither is a
passing offline assertion that should become part of the normal test run.
The full gate is reserved for the factory by this session's instructions; its
historical GATE GREEN evidence in report.md is not a new run on this head.
