start: read AGENTS.md, docs/expansion, header; add elliptic fns to wasm and excel
read wasm lib.rs, js wrapper; plan: encode u64/i64 as hi/lo f64 pairs in args/results, add fns 54+ to wasm, BigInt API in js, text in excel
- 2026-12-26T01:31:31Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-7ab0c4b3ccf44e40bbbd3118de7701a9.md.
wasm lib.rs: curve fns 54..72 added (hi/lo f64 pairs); next build, then JS wrapper
committed wasm rust part; next js wrapper+d.ts
js wrapper + d.ts written; building wasm, tsc, check-types
wasm+js done & tested (wasm/tests/curve.mjs). next: run other wasm tests, excel, docs
excel/src functions.ts+register.ts written (21 fns, text for 64-bit); next generate functions.json, fix tests, docs
excel src written; next: functions.json gen, tests, docs
excel curve.test.ts written; docs next (excel.md sections, wasm.md, README js, functions.md, expansion, changelog)
docs: generating excel.md sections via /tmp script; then wasm.md, README js, functions.md, expansion, changelog
docs done; running lints/tests: eslint, prettier, folder_coverage, package.mjs
final: all focused checks green; gate not run
