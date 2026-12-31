//! The packaged crate runs without repository sources or optional programs.

use std::path::Path;
use std::process::Command;

#[test]
fn archive_excludes_repository_only_folders() {
    // Given the package file list, when checking its entries, then repository-only folders are absent.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() {
        eprintln!("package isolation: no tools folder in this package; list check skipped");
        return;
    }
    let output = Command::new("cargo")
        .args(["package", "--list", "--allow-dirty", "--offline"])
        .current_dir(root)
        .output()
        .expect("cargo must run in the repository");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let files = String::from_utf8(output.stdout).expect("UTF-8 package list");
    for folder in [
        ".github/",
        "tools/",
        "docs/guide/",
        "python/",
        "capi/",
        "wasm/",
    ] {
        assert!(
            !files.lines().any(|path| path.starts_with(folder)),
            "package includes {folder}"
        );
    }
    assert!(
        files
            .lines()
            .any(|path| path == "tests/package_isolation.rs")
    );
}

#[test]
fn unpacked_archive_has_no_repository_tools() {
    // Given the isolated archive run, when checking files and programs, then repository tools are unavailable.
    if std::env::var("RICEMATH_PACKAGE_TEST").as_deref() != Ok("1") {
        eprintln!("package isolation: checked by the unpacked archive runner");
        return;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for folder in [
        ".github",
        "tools",
        "docs/guide",
        "python",
        "capi",
        "wasm",
        "vendor",
    ] {
        assert!(!root.join(folder).exists(), "archive has {folder}");
    }
    for program in ["python3", "node", "git"] {
        assert!(
            !Command::new(program)
                .arg("--version")
                .output()
                .is_ok_and(|out| out.status.success()),
            "{program} is available in the archive test"
        );
    }
}

#[test]
fn package_report_preserves_diagnostics_and_rejects_failed_or_empty_runs() {
    // Given package test output, when summarized, then diagnostics survive and failures stay failures.
    use std::io::Write;
    use std::process::Stdio;

    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() {
        eprintln!("package isolation: no tools folder; report check skipped");
        return;
    }
    for (input, passed, success) in [
        (
            "linker diagnostic\ntest result: ok. 3 passed; 0 failed;\n",
            3,
            true,
        ),
        ("launcher diagnostic\n", 0, false),
        (
            "test result: ok. 2 passed; 0 failed;\ntest result: FAILED. 1 passed; 1 failed;\n",
            2,
            false,
        ),
    ] {
        let mut child = Command::new("awk")
            .args(["-f", "tools/package_test/report.awk"])
            .current_dir(root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("awk must run in the repository");
        child
            .stdin
            .take()
            .unwrap()
            .write_all(input.as_bytes())
            .unwrap();
        let output = child.wait_with_output().unwrap();
        let text = String::from_utf8(output.stdout).unwrap();
        assert_eq!(output.status.success(), success, "{text}");
        assert!(text.starts_with(input), "diagnostics missing: {text}");
        assert!(
            text.contains(&format!("package test: {passed} tests passed")),
            "{text}"
        );
    }
}

#[test]
fn package_runner_preserves_inherited_priority_and_cargo_failures() {
    // Given a lower inherited priority, when the package runner starts, then tests still run and cargo failures propagate.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() {
        eprintln!("package isolation: no tools folder; priority check skipped");
        return;
    }
    let output = Command::new("bash")
        .arg("tools/package_test/check_priority.sh")
        .current_dir(root)
        .output()
        .expect("package runner priority regression must run");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
