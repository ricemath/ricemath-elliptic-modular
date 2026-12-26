Plan: read Cargo.toml include, tests; add package step to gate.sh, release-ci.yml, capi test, changelog.
found: cargo package offline fails (ricemath-core 0.1.3 unpublished); trying --config patch to vendor path
script tools/package_test/run.sh works w/ patch; now finding which tests break in package
5 test files fail to compile in package; excluding repo-only tests via ! in include; next split uncertain_nome/sverif if they fail
split uncertain_nome docs test to repo_uncertain_nome_docs.rs; Cargo include negations added; running script
