I will inspect the repository rules and existing WASM number-form generator and bindings.
I will preserve the current public API and implement only missing number forms and coverage.
I will run focused language tests and relevant lint steps; the factory runs the full gate.
The table and C ratio ABI exist. Added a table-driven generator, shared conversion logic and generated declarations; building WASM for focused tests.
- 2027-01-01T16:07:58Z launcher: no commit for 60 s; 219 s elapsed. Files changed so far: CHANGELOG.d/sverif-5-recheck-after-the-last-fixes.md, docs/sverif/followups.md, docs/sverif/report.md, docs/worker-notes/demand-cf9242a3b6c24f8ebd2ddc54542189ff.md, tests/sverif/report_recheck.rs, tools/gate.d/56-sverif-recheck.sh, tools/gen_wasm_number_forms.py, wasm/js/elliptic-modular.d.ts, wasm/js/elliptic-modular.js, wasm/js/generated-number-forms.d.ts, wasm/js/generated-number-forms.js, wasm/js/package.json.
Focused tests found test-side issues in README argument extraction and encoded C status matching; fixing them and checking all generated examples. Generator, TypeScript and shared lint checks pass.
Ratio boundary and one-rounding tests pass. Running full WASM fixture replay, existing curve/uncertainty tests, README examples and affected Excel tests; full workspace fmt and clippy checks are in progress.
All 5,560 fixture rows match, plus 140 uncertainty reference rows and existing curve checks. mw-test does not dispatch TypeScript here, so the affected Excel tests use the exact Node invocation from the project gate.
