Plan: read Cargo.toml include, tests; add package step to gate.sh, release-ci.yml, capi test, changelog.
found: cargo package offline fails (ricemath-core 0.1.3 unpublished); trying --config patch to vendor path
script tools/package_test/run.sh works w/ patch; now finding which tests break in package
5 test files fail to compile in package; excluding repo-only tests via ! in include; next split uncertain_nome/sverif if they fail
split uncertain_nome docs test to repo_uncertain_nome_docs.rs; Cargo include negations added; running script
- 2026-12-26T15:29:27Z launcher: no commit for 60 s; 182 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-5d770aac5ce24f07875cbd999edb919a.md, tests/repo_uncertain_nome_docs.rs, tests/uncertain_nome.rs, tools/package_test/run.sh.
- 2026-12-26T15:31:29Z launcher: no commit for 60 s; 303 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-5d770aac5ce24f07875cbd999edb919a.md, tests/repo_uncertain_nome_docs.rs, tests/uncertain_nome.rs, tools/package_test/run.sh.
package script ok (cargo clean -p needed for stale MANIFEST_DIR); remaining fails: sverif audit_build_constraints, audit_later_list; doc_examples readme_and_guide_links_resolve -> split into repo files
- 2026-12-26T15:34:00Z launcher: no commit for 60 s; 455 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-5d770aac5ce24f07875cbd999edb919a.md, tests/doc_examples.rs, tests/repo_doc_links.rs, tests/repo_sverif_audit.rs, tests/repo_uncertain_nome_docs.rs, tests/sverif.rs, tests/uncertain_nome.rs, tools/package_test/run.sh.
package test green: 460 tests. next: gate.sh step, release-ci.yml, capi test, changelog, trim support files
- 2026-12-26T15:35:32Z launcher: no commit for 60 s; 546 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-5d770aac5ce24f07875cbd999edb919a.md, tests/doc_examples.rs, tests/repo_doc_links.rs, tests/repo_sverif_audit.rs, tests/repo_uncertain_nome_docs.rs, tests/sverif.rs, tests/uncertain_nome.rs, tools/gate.sh, tools/package_test/run.sh.
- 2026-12-26T15:36:32Z launcher: no commit for 60 s; 607 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-5d770aac5ce24f07875cbd999edb919a.md, tests/doc_examples.rs, tests/repo_doc_links.rs, tests/repo_sverif_audit.rs, tests/repo_uncertain_nome_docs.rs, tests/sverif.rs, tests/uncertain_nome.rs, tools/gate.sh, tools/package_test/run.sh.
gate step + Cargo include done; now release-ci.yml
release-ci.yml + template + cross.toml done; next mjs test, ci-template.md, CHANGELOG, aarch64 check
mjs test pass, changelog+docs done; checking aarch64
all done; committing
