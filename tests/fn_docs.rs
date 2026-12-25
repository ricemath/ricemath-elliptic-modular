//! Behavioral checks for the public-function documentation gate.

use std::{fs, process::Command};

#[cfg(unix)]
mod tool_present;
#[cfg(unix)]
use tool_present::tool_present;

#[cfg(unix)]
#[test]
fn public_function_docs_gate() -> Result<(), Box<dyn core::error::Error>> {
    if !tool_present("python3", "--version") {
        return Ok(());
    }
    let root = std::env::temp_dir().join(format!("fn-docs-{}", std::process::id()));
    fs::create_dir_all(root.join("src/nested"))?;
    let source = root.join("src/nested/sample.rs");
    let check = || {
        Command::new("python3")
            .args(["-I", "tools/lint/check_fn_docs.py"])
            .arg(&root)
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .output()
    };
    // Given missing sections, when checking, then report the path, line and every heading.
    fs::write(&source, "pub fn missing() -> Result<(), Error> {}\n")?;
    let output = match check() {
        Ok(output) => output,
        Err(error) => {
            eprintln!("SKIP public_function_docs_gate: cannot start python3: {error}");
            fs::remove_dir_all(root)?;
            return Ok(());
        }
    };
    assert_eq!(output.status.code(), Some(1));
    let message = String::from_utf8(output.stdout)?;
    for expected in [
        "src/nested/sample.rs:1",
        "Usage",
        "Examples",
        "See also",
        "Errors",
    ] {
        assert!(message.contains(expected), "missing diagnostic: {message}");
    }
    // Given complete docs and an attribute, when checking a multiline Result, then pass.
    let docs = "/// # Usage\n/// Call it.\n/// # Examples\n/// ```\n/// call();\n/// ```\n/// # See also\n/// Related.\n";
    fs::write(
        &source,
        format!(
            "{docs}/// # Errors\n/// Invalid input.\n#[must_use]\npub\nfn complete()\n -> core::result::Result<(), Error> {{}}\n{docs}pub const fn value(input: Result<(), Error>) -> bool {{ true }}\n// pub fn ignored() {{}}\npub(crate) fn internal() {{}}\nfn private() {{}}\n"
        ),
    )?;
    assert!(check()?.status.success());
    // Given a Result without Errors, when checking, then reject only the missing section.
    fs::write(
        &source,
        format!("{docs}pub fn fallible()\n -> Result<(), Error> {{}}\n"),
    )?;
    let output = check()?;
    assert_eq!(output.status.code(), Some(1));
    let message = String::from_utf8(output.stdout)?;
    assert!(message.contains("missing # Errors"), "{message}");
    assert!(!message.contains("missing # Usage"), "{message}");
    // Given headings inside an example, when checking, then they do not count as sections.
    fs::write(
        &source,
        "/// ```text\n/// # Usage\n/// # Examples\n/// # See also\n/// ```\npub fn fake() {}\n",
    )?;
    assert_eq!(check()?.status.code(), Some(1));
    // Given literal and commented signatures, when checking, then ignore them.
    fs::write(
        &source,
        "/* pub fn comment() {} */\nconst TEXT: &str = r#\"pub fn literal() {}\"#;\n",
    )?;
    assert!(check()?.status.success());
    // Given the crate sources, when checking their public functions, then pass.
    let output = Command::new("python3")
        .args(["-I", "tools/lint/check_fn_docs.py"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8(output.stdout)?
    );
    fs::remove_dir_all(root)?;
    Ok(())
}
