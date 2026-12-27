//! Linux: the shared library has the SONAME lib<name>.so, and a program linked with its full path needs only the short name.
#![cfg(all(test, target_os = "linux"))]
use std::{path::PathBuf, process::Command};

const LIB: &str = "libricemath_elliptic_modular_capi.so";

fn built_library() -> Result<PathBuf, String> {
    // An integration test does not build the cdylib, so build it with the same cargo and profile.
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut build = Command::new(cargo);
    build.args([
        "build",
        "--offline",
        "--lib",
        "-p",
        "ricemath-elliptic-modular-capi",
    ]);
    if !cfg!(debug_assertions) {
        build.arg("--release");
    }
    let status = build
        .status()
        .map_err(|e| format!("cargo build runs: {e}"))?;
    if !status.success() {
        return Err("cargo build of the C library failed".to_string());
    }
    // The test binary is under target/<profile>/; the cdylib is in target/<profile>/.
    let exe = std::env::current_exe().map_err(|e| format!("test binary path: {e}"))?;
    let profile = exe.ancestors().find(|dir| {
        matches!(
            dir.file_name().and_then(|n| n.to_str()),
            Some("debug" | "release")
        ) && dir.parent().and_then(|p| p.file_name()) == Some(std::ffi::OsStr::new("target"))
    });
    profile
        .map(|dir| dir.join(LIB))
        .ok_or_else(|| "target profile folder not found".to_string())
}

fn dynamic_section(path: &PathBuf) -> Result<String, String> {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .map_err(|e| format!("readelf runs: {e}"))?;
    if !out.status.success() {
        return Err(format!("readelf -d failed on {}", path.display()));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn needed_names(section: &str) -> Vec<String> {
    section
        .lines()
        .filter(|line| line.contains("(NEEDED)"))
        .filter_map(|line| line.split("Shared library: [").nth(1))
        .filter_map(|rest| rest.split(']').next())
        .map(str::to_owned)
        .collect()
}

#[test]
fn shared_library_has_short_soname() -> Result<(), String> {
    let lib = built_library()?;
    assert!(lib.exists(), "missing {}", lib.display());
    let section = dynamic_section(&lib)?;
    assert!(
        section.contains(&format!("Library soname: [{LIB}]")),
        "SONAME is not {LIB}:\n{section}"
    );
    Ok(())
}

#[test]
fn program_linked_by_full_path_needs_short_name() -> Result<(), String> {
    let lib = built_library()?;
    assert!(lib.exists(), "missing {}", lib.display());
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let out_dir = std::env::temp_dir().join(format!("soname-{}", std::process::id()));
    std::fs::create_dir_all(&out_dir).map_err(|e| format!("temp folder: {e}"))?;
    let program = out_dir.join("soname-smoke");
    let status = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic"])
        .arg("-I")
        .arg(root.join("capi/include"))
        .arg(root.join("capi/tests/smoke.c"))
        .arg(&lib)
        .args(["-lm", "-ldl", "-lpthread", "-o"])
        .arg(&program)
        .status()
        .map_err(|e| format!("cc runs: {e}"))?;
    assert!(status.success(), "cc failed to link with the full path");
    let needed = needed_names(&dynamic_section(&program)?);
    let _ = std::fs::remove_dir_all(&out_dir);
    assert!(
        needed.iter().any(|name| name == LIB),
        "NEEDED list lacks {LIB}: {needed:?}"
    );
    assert!(
        needed.iter().all(|name| !name.contains('/')),
        "NEEDED list holds a path: {needed:?}"
    );
    Ok(())
}
