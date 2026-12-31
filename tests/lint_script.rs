//! `tools/lint.sh` lints only the languages that a branch changed, exits 1 with the language name
//! on a finding, and fails when a tool is missing. The test uses a small PATH with a false linter.
//!
//! The crate package has no tools/ folder, git or sh may be absent, so the test then passes with a message.

#![cfg(unix)]

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const BASIC_TOOLS: [&str; 13] = [
    "sh", "git", "mktemp", "grep", "sort", "cut", "sed", "dirname", "cat", "touch", "rm", "tee",
    "env",
];

fn find_tool(name: &str) -> Option<PathBuf> {
    ["/usr/bin", "/bin"]
        .iter()
        .map(|dir| Path::new(dir).join(name))
        .find(|path| path.exists())
}

fn run(dir: &Path, bin: &Path, program: &str, args: &[&str]) -> Output {
    Command::new(bin.join(program))
        .args(args)
        .current_dir(dir)
        .env("PATH", bin)
        .env("HOME", dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .expect("run a command")
}

fn git(dir: &Path, bin: &Path, args: &[&str]) {
    let all = [
        &["-c", "user.name=t", "-c", "user.email=t@example.com"][..],
        args,
    ]
    .concat();
    let out = run(dir, bin, "git", &all);
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

fn lint(dir: &Path, bin: &Path, args: &[&str]) -> (Option<i32>, String) {
    let all = [&["tools/lint.sh"][..], args].concat();
    let out = run(dir, bin, "sh", &all);
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.code(), text)
}

#[test]
fn lint_script_selects_languages_and_reports_findings() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/lint.sh");
    if !script.is_file() {
        eprintln!("lint_script: tools/lint.sh is not in this package; test skipped");
        return;
    }
    let base = std::env::temp_dir().join(format!("lint-script-test-{}", std::process::id()));
    let bin = base.join("bin");
    let repo = base.join("repo");
    fs::create_dir_all(&bin).expect("make bin");
    fs::create_dir_all(repo.join("tools")).expect("make repo");
    for tool in BASIC_TOOLS {
        let Some(path) = find_tool(tool) else {
            eprintln!("lint_script: {tool} is not available; test skipped");
            return;
        };
        symlink(path, bin.join(tool)).expect("link tool");
    }
    fs::copy(&script, repo.join("tools/lint.sh")).expect("copy script");
    for folder in ["wasm", "matlab"] {
        fs::create_dir_all(repo.join(folder)).expect("make folder");
        fs::write(repo.join(folder).join("a.js"), "ok\n").expect("write file");
    }
    git(&repo, &bin, &["init", "-q"]);
    git(&repo, &bin, &["add", "-A"]);
    git(&repo, &bin, &["commit", "-q", "-m", "start"]);
    git(
        &repo,
        &bin,
        &["update-ref", "refs/remotes/origin/main", "HEAD"],
    );

    // Given a clean branch, then no language is named.
    let (code, text) = lint(&repo, &bin, &[]);
    assert_eq!(code, Some(0), "{text}");
    assert!(!text.contains("lint:"), "{text}");

    // Given a tool that is not installed, when the script needs it, then it fails.
    fs::write(repo.join("wasm/b.js"), "ok\n").expect("write file");
    let (code, text) = lint(&repo, &bin, &[]);
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("node is not installed"), "{text}");

    // Given a new file of one language, then only this language is linted.
    fs::write(
        bin.join("node"),
        "#!/bin/sh\ngrep -q BAD \"$2\" && exit 1\nexit 0\n",
    )
    .expect("fake node");
    fs::write(bin.join("mh_lint"), "#!/bin/sh\nexit 0\n").expect("fake mh_lint");
    for fake in ["node", "mh_lint"] {
        let path = bin.join(fake);
        let mut mode = fs::metadata(&path).expect("mode").permissions();
        std::os::unix::fs::PermissionsExt::set_mode(&mut mode, 0o755);
        fs::set_permissions(&path, mode).expect("set mode");
    }
    let (code, text) = lint(&repo, &bin, &[]);
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("lint: wasm is done"), "{text}");
    assert!(!text.contains("matlab"), "{text}");

    // Given a finding, then the script exits 1 and names the language.
    fs::write(repo.join("wasm/b.js"), "BAD\n").expect("write file");
    git(&repo, &bin, &["add", "-A"]);
    let (code, text) = lint(&repo, &bin, &[]);
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("lint: wasm has findings"), "{text}");

    let _ = fs::remove_dir_all(&base);
}
