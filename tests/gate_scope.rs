//! The review gate scope rules (`tools/gate_scope.py`) pass their own self-test.
//!
//! The crate package has no tools/ folder and may be built without python3, so the test
//! passes with a message in those cases.

use std::path::Path;
use std::process::Command;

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
