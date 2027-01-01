//! The review gate scope rules (`tools/gate_scope.py`) pass their own self-test.
//!
//! The crate package has no tools/ folder and may be built without python3, so the test
//! passes with a message in those cases.

use std::path::Path;
use std::process::Command;

fn check_rules(rules: &str) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/gate_scope.py").is_file() {
        return;
    }
    let script = format!(
        "import runpy\ns = runpy.run_path('tools/gate_scope.py')\nglobals().update(s)\n{rules}"
    );
    let run = match Command::new("python3")
        .args(["-I", "-c", &script])
        .current_dir(root)
        .output()
    {
        Ok(out) => out,
        Err(err) => {
            eprintln!("gate_scope: python3 is not available ({err}); test skipped");
            return;
        }
    };
    assert!(
        run.status.success(),
        "gate_scope rules failed:\n{}\n{}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
}

#[test]
fn language_changes_keep_dependencies_and_repository_checks() {
    // Given one language changes, when scoped, then its prerequisites and global checks remain.
    check_rules(
        r#"
assert kept(['php/src/example.php']) == {'php'}
assert kept(['excel/src/example.ts']) == {'excel', 'xll', 'wasm'}
assert kept(['excel-xll/src/example.c']) == {'xll', 'excel', 'wasm'}
gate = 'step "cargo test"\ntrue\nstep "PHP package tests"\ntrue\nstep "Go: tests"\ntrue\nstep "user pages: checks"\ntrue\nprintf "GATE GREEN"\n'
short, omitted = shorten(gate, kept(['php/src/example.php']))
assert 'PHP package tests' in short and 'user pages: checks' in short
assert 'cargo test' in omitted and 'Go: tests' in omitted
gate = 'step "XLL: wine"\nWINEDEBUG=-all wine target/xll/harness.exe\nstep "user pages: checks"\ntrue\nprintf "GATE GREEN"\n'
short, omitted = shorten(gate, {'php'})
assert 'wine target/xll/harness.exe' not in short
assert 'XLL: wine' in omitted and 'user pages: checks' in short
gate = 'step "Go: build"\nSHARED="target/shared"\ntrue\nstep "PHP package tests"\nprintf "%s" "$SHARED"\n'
short, omitted = shorten(gate, {'php'})
assert 'Go: build' not in omitted and '$SHARED' in short
assert not uses('if out=$(printf ok); then\n  printf "%s" "$out"\nfi\n', 'out')
"#,
    );
}

#[test]
fn rust_tests_keep_rust_without_language_bindings_and_core_changes_fall_back() {
    // Given tests change, when scoped, then Rust checks remain and language checks leave.
    check_rules(
        r#"
assert kept(['tests/example.rs']) == {'rust'}
assert kept(['tests/common/mod.rs', 'tests/fixtures/example.tsv']) == {'rust'}
assert kept(['src/lib.rs']) is None
assert kept(['capi/src/lib.rs']) is None
assert kept(['tests/example.rs', 'src/lib.rs']) is None
gate = 'step "cargo test"\ntrue\nstep "cargo clippy -D warnings"\ntrue\nstep "Go: tests"\ntrue\nstep "user pages: checks"\ntrue\nprintf "GATE GREEN"\n'
short, omitted = shorten(gate, kept(['tests/example.rs']))
assert 'cargo test' in short and 'cargo clippy -D warnings' in short
assert 'Go: tests' in omitted and 'user pages: checks' in short
"#,
    );
}

#[test]
fn language_gate_parts_gap_files_and_lint_files_have_owners() {
    // Given language support files change, when classified, then only their language is selected.
    check_rules(
        r#"
for name in ['tools/gate.d/70-php.sh', 'tools/language_gaps/php.txt',
             'tools/lint/php.toml', 'tools/lint/baseline.d/php.txt']:
    assert kept([name]) == {'php'}, name
assert kept(['tools/gate.d/70-excel-xll.sh']) == {'xll', 'excel', 'wasm'}
for name in ['tools/gate.d/60-lint.sh', 'tools/gate.d/64-language-gate-tools.sh',
             'tools/lint/check_lints.py', 'tools/lint/baseline.d/_frame.txt']:
    assert kept([name]) is None, name
"#,
    );
}

#[test]
fn unread_docs_stay_neutral_and_unknown_files_fall_back() {
    // Given text changes, when scoped, then repository checks run; unknown paths use the whole gate.
    check_rules(
        r#"
for name in ['AGENTS.md', 'README.md', 'docs/guide/overview.md', 'docs/worker-notes/run.md']:
    assert kept([name]) == set(), name
    assert kept(['php/example.php', name]) == {'php'}, name
assert kept(['docs/wasm.md']) == {'wasm', 'excel', 'sheets'}
assert kept(['unknown/file.xyz']) is None
assert kept(['php/example.php', 'unknown/file.xyz']) is None
assert kept([]) is None
"#,
    );
}

#[test]
fn gate_scope_self_test_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/gate_scope.py");
    if !script.is_file() {
        eprintln!("gate_scope: tools/gate_scope.py is not in this package; test skipped");
        return;
    }
    let run = match Command::new("python3")
        .args(["-I", "tools/gate_scope.py", "--self-test"])
        .current_dir(root)
        .output()
    {
        Ok(out) => out,
        Err(err) => {
            eprintln!("gate_scope: python3 is not available ({err}); test skipped");
            return;
        }
    };
    let text = String::from_utf8_lossy(&run.stdout);
    assert!(run.status.success(), "gate_scope self-test failed:\n{text}");
    assert!(
        text.contains("gate_scope self-test: ok"),
        "unexpected output:\n{text}"
    );
}
