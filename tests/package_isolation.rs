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
