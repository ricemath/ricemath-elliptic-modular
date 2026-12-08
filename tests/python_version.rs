//! The Python package has the version of the crate. The gate runs this check with `cargo test`.

use std::path::Path;

/// The `version` of the `[project]` table of a `pyproject.toml`.
fn project_version(pyproject: &str) -> Option<&str> {
    pyproject
        .lines()
        .skip_while(|line| line.trim() != "[project]")
        .skip(1)
        .take_while(|line| !line.starts_with('['))
        .find_map(|line| {
            let (key, value) = line.split_once('=')?;
            (key.trim() == "version").then(|| value.trim().trim_matches('"'))
        })
}

fn check(pyproject: &str, crate_version: &str) -> Result<(), String> {
    match project_version(pyproject) {
        Some(version) if version == crate_version => Ok(()),
        found => Err(format!(
            "python/pyproject.toml version {found:?} differs from Cargo.toml version {crate_version:?}"
        )),
    }
}

#[test]
fn pyproject_version_equals_the_crate_version() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    // The crates.io package has no python/ folder.
    if !root.join("python").is_dir() {
        return;
    }
    let pyproject = std::fs::read_to_string(root.join("python/pyproject.toml")).unwrap();
    check(&pyproject, env!("CARGO_PKG_VERSION")).unwrap();
}

#[test]
fn check_fails_when_the_versions_differ() {
    let pyproject = "[project]\nname = \"x\"\nversion = \"9.9.8\"\n";
    assert!(check(pyproject, "9.9.8").is_ok());
    assert!(check(pyproject, "9.9.9").is_err());
}

#[test]
fn check_fails_without_a_project_version() {
    assert!(check("[project]\nname = \"x\"\n", "9.9.9").is_err());
    assert!(check("[project]\n[tool.x]\nversion = \"9.9.9\"\n", "9.9.9").is_err());
}
