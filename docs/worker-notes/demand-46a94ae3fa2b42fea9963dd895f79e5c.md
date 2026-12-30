Plan: pin libm, add tests edge_inputs/properties/api_names, fix faults found.
edge_inputs written; first fault: jacobi_sn(MAX,0.2)=NaN; fixing in src/jacobi.rs
properties/edge/api_names written; go fix done; now pins + report gaps + libm test + changelog
- 2026-12-30T22:08:23Z launcher: no commit for 62 s; 291 s elapsed. Files changed so far: CHANGELOG.d/edge-property-pin-tests.md, Cargo.toml, docs/validation-gaps.tsv, docs/worker-notes/demand-46a94ae3fa2b42fea9963dd895f79e5c.md, go/jacobi.go, src/jacobi.rs, tests/api_names.rs, tests/edge_inputs.rs, tests/plain_api_unchanged.rs, tests/properties.rs, tests/repo_sverif_audit.rs.
- 2026-12-30T22:09:27Z launcher: no commit for 62 s; 354 s elapsed. Files changed so far: CHANGELOG.d/edge-property-pin-tests.md, Cargo.toml, docs/validation-gaps.tsv, docs/worker-notes/demand-46a94ae3fa2b42fea9963dd895f79e5c.md, go/jacobi.go, src/jacobi.rs, tests/api_names.rs, tests/edge_inputs.rs, tests/plain_api_unchanged.rs, tests/properties.rs, tests/repo_sverif_audit.rs.
all focused tests pass; final
