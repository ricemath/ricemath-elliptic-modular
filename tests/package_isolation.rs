//! The archive test must run without repository sources or optional programs.

#[test]
fn package_runner_is_isolated_and_checks_both_feature_modes() {
    // Given the runner, when inspecting its commands, then tests use an isolated dependency and locked builds.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() {
        eprintln!("package isolation: no tools folder in this package; check skipped");
        return;
    }
    let runner = std::fs::read_to_string(root.join("tools/package_test/run.sh"))
        .expect("package runner must exist in the repository");
    assert!(runner.contains("/num-core"));
    assert!(runner.contains("cargo test --offline --locked -j 2"));
    assert!(runner.contains("--no-default-features"));
    assert!(runner.contains("rustdoc"));
}
