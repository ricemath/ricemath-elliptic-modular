//! The optional uncertainty header: layout, two headers together, note text, release shipping.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test file: a failure must stop the test"
)]
use std::fs;
#[cfg(all(unix, not(target_env = "musl")))]
use std::{path::PathBuf, process::Command};

#[cfg(all(unix, not(target_env = "musl")))]
mod tool_present;
#[cfg(all(unix, not(target_env = "musl")))]
use tool_present::tool_present;

#[cfg(all(unix, not(target_env = "musl")))]
fn library_archive() -> PathBuf {
    let executable = std::env::current_exe().unwrap();
    let profile = executable
        .ancestors()
        .find(|path| {
            path.file_name()
                .is_some_and(|name| name == "debug" || name == "release")
        })
        .unwrap()
        .to_path_buf();
    let archive = "libricemath_elliptic_modular_capi.a";
    let mut candidates = vec![profile.join(archive), profile.join("deps").join(archive)];
    let mut folders = vec![profile.join("build")];
    for _ in 0..3 {
        let mut next = Vec::new();
        for folder in folders {
            for entry in fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    candidates.push(path.join(archive));
                    next.push(path);
                }
            }
        }
        folders = next;
    }
    candidates
        .into_iter()
        .filter(|path| path.is_file())
        .max_by_key(|path| fs::metadata(path).and_then(|meta| meta.modified()).ok())
        .expect("C static library was not built")
}

#[cfg(all(unix, not(target_env = "musl")))]
fn build_and_run(compiler: &str, standard: &str, source: &str) {
    // Given a C or C++ program with both headers, when compiled, linked and run, then it succeeds.
    if !tool_present(compiler, "--version") {
        return;
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let directory = std::env::temp_dir().join(format!(
        "ricemath-uncertain-{}-{compiler}",
        std::process::id()
    ));
    fs::create_dir_all(&directory).unwrap();
    let binary = directory.join("check");
    let compile = Command::new(compiler)
        .args([standard, "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(root.join("include"))
        .arg("-I")
        .arg(root.join("tests/uncertain"))
        .arg(root.join("tests/uncertain").join(source))
        .arg(library_archive())
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&binary)
        .output()
        .unwrap();
    assert!(
        compile.status.success(),
        "{}",
        String::from_utf8_lossy(&compile.stderr)
    );
    let run = Command::new(&binary).output().unwrap();
    assert!(run.status.success(), "exit {:?}", run.status.code());
    fs::remove_dir_all(directory).unwrap();
}

#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn c99_layout_two_headers_and_note_text() {
    build_and_run("cc", "-std=c99", "check.c");
}

#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn cpp_two_headers_compile_and_link() {
    build_and_run("c++", "-std=c++11", "check.cpp");
}

#[test]
fn note_text_is_never_null_and_differs_by_kind() {
    // Given notes 0, kind 1 at position 2, kind 2 and unknown values, when asked, then texts are static.
    use core::ffi::CStr;
    let text = |note: i32| {
        let p = ricemath_elliptic_modular_capi::rm_elliptic_note_text(note);
        assert!(!p.is_null());
        // SAFETY: the function returns a static null-terminated string.
        unsafe { CStr::from_ptr(p) }.to_str().unwrap().to_owned()
    };
    let (a, b, c) = (text(0), text(1 + 256 * 3), text(2));
    assert!(a != b && a != c && b != c);
    assert!(!text(i32::MIN).is_empty() && !text(77).is_empty());
}

#[test]
fn release_workflow_ships_the_header() {
    // Given the release workflow, when read, then the archive copy and listing check name the header.
    let text = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../.github/workflows/c-release.yml"
    ))
    .unwrap();
    assert!(text.contains("LIB_HEADER_UNCERTAIN: ricemath_elliptic_uncertain.h"));
    assert!(text.contains("capi/include/\"$LIB_HEADER_UNCERTAIN\""));
    assert!(text.contains("include/$LIB_HEADER_UNCERTAIN"));
}

#[test]
fn symbol_check_reads_both_headers() {
    // Given the gate, when the names check runs, then it reads both headers.
    let gate =
        fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../tools/gate.sh")).unwrap();
    assert!(gate.contains("ricemath_elliptic.h capi/include/ricemath_elliptic_uncertain.h"));
}
