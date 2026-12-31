//! Linux: the shared library has the SONAME lib<name>.so, and a program linked with its full path needs only the short name.
#![cfg(all(test, target_os = "linux"))]
use std::io::Write;
use std::{path::PathBuf, process::Command};

const LIB: &str = "libricemath_elliptic_modular_capi.so";

fn host_target() -> Option<String> {
    let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let output = Command::new(rustc).arg("-vV").output().ok()?;
    if !output.status.success() {
        return None;
    }
    String::from_utf8(output.stdout)
        .ok()?
        .lines()
        .find_map(|line| line.strip_prefix("host: ").map(str::to_owned))
}

fn target_triple(exe: &std::path::Path) -> Option<String> {
    exe.ancestors()
        .find(|path| {
            matches!(
                path.file_name().and_then(|name| name.to_str()),
                Some("debug" | "release")
            )
        })?
        .parent()?
        .file_name()?
        .to_str()
        .filter(|name| *name != "target")
        .map(str::to_owned)
}

fn built_library() -> Result<Option<PathBuf>, String> {
    let exe = std::env::current_exe().map_err(|e| format!("test binary path: {e}"))?;
    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let target_dir =
        std::env::var_os("CARGO_TARGET_DIR").map_or_else(|| root.join("target"), PathBuf::from);
    let triple = target_triple(&exe);
    let mut candidates = vec![target_dir.join(profile)];
    if let Some(triple) = &triple {
        candidates.push(target_dir.join(triple).join(profile));
    }
    candidates.push(root.join("release"));
    if let Some(path) = find_library(&candidates) {
        return Ok(Some(path));
    }

    let cross_target = triple
        .as_deref()
        .zip(host_target().as_deref())
        .is_some_and(|(target, host)| target != host);
    if cfg!(target_env = "musl") || cross_target {
        let _ = std::io::stdout()
            .lock()
            .write_all(b"soname test skipped: shared C library is unavailable for this target\n");
        return Ok(None);
    }

    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut build = Command::new(cargo);
    build.args([
        "build",
        "--offline",
        "--lib",
        "-p",
        "ricemath-elliptic-modular-capi",
    ]);
    if profile == "release" {
        build.arg("--release");
    }
    let status = build
        .status()
        .map_err(|error| format!("cargo build runs: {error}"))?;
    if !status.success() {
        return Err("cargo build of the C library failed".to_owned());
    }
    if let Some(path) = find_library(&candidates) {
        return Ok(Some(path));
    }
    Err(format!(
        "missing shared library {}",
        candidates_description(&target_dir, profile, triple.as_deref())
    ))
}

fn find_library(directories: &[PathBuf]) -> Option<PathBuf> {
    directories
        .iter()
        .map(|directory| directory.join(LIB))
        .find(|path| path.is_file())
}

fn candidates_description(
    target_dir: &std::path::Path,
    profile: &str,
    triple: Option<&str>,
) -> String {
    let mut dirs = vec![target_dir.join(profile)];
    if let Some(triple) = triple {
        dirs.push(target_dir.join(triple).join(profile));
    }
    dirs.push(PathBuf::from("release"));
    dirs.iter()
        .map(|dir| dir.join(LIB).display().to_string())
        .collect::<Vec<_>>()
        .join(", ")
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
    let Some(lib) = built_library()? else {
        return Ok(());
    };
    let section = dynamic_section(&lib)?;
    assert!(
        section.contains(&format!("Library soname: [{LIB}]")),
        "SONAME is not {LIB}:\n{section}"
    );
    Ok(())
}

#[test]
fn program_linked_by_full_path_needs_short_name() -> Result<(), String> {
    let Some(lib) = built_library()? else {
        return Ok(());
    };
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
