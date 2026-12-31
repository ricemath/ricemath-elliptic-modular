//! Tests of `tools/bibliography.py --check`: each failure rule on a small sample repository.

use std::{fs, path::PathBuf, process::Command, sync::OnceLock};

const WORKS: &str =
    "[w1]\nkind = \"paper\"\nauthors = [\"A, B.\"]\ntitle = \"T\"\nyear = 2000\nchecked = \"no\"\n";
const FUNCS: &str = "[\"alpha\"]\nkind = \"algorithm\"\nmethod = \"docs/methods/m.md#alpha\"\nrefs = [{ work = \"w1\", locator = \"p. 1\", read = \"direct\", role = \"formula\" }]\n";

fn sample(name: &str, funcs: &str, gaps: &str, first: &str, src: &str) -> PathBuf {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("bib-{name}"));
    let _ = fs::remove_dir_all(&root);
    for dir in [
        "src",
        "docs/bibliography",
        "docs/methods",
        "docs/pages",
        "spec",
    ] {
        fs::create_dir_all(root.join(dir)).unwrap();
    }
    fs::write(root.join("src/lib.rs"), src).unwrap();
    fs::write(root.join("docs/bibliography/works.toml"), WORKS).unwrap();
    fs::write(root.join("docs/bibliography/functions.toml"), funcs).unwrap();
    fs::write(root.join("docs/missing-citations.txt"), gaps).unwrap();
    fs::write(root.join("docs/bibliography/first-gaps.txt"), first).unwrap();
    fs::write(root.join("docs/methods/m.md"), "# M\n\n## alpha\nText.\n").unwrap();
    root
}

fn tools_available() -> bool {
    static AVAILABLE: OnceLock<bool> = OnceLock::new();
    *AVAILABLE.get_or_init(|| {
        let tools = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tools");
        if !tools.exists() {
            println!("bibliography tests skipped: tools/ is unavailable in the unpacked crate");
            return false;
        }
        assert!(
            tools.join("bibliography.py").is_file(),
            "tools/ exists but tools/bibliography.py is missing"
        );
        true
    })
}

fn run(root: &PathBuf, flag: &str) -> (bool, String) {
    let tool = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tools/bibliography.py");
    let out = Command::new("python3")
        .arg("-I")
        .arg(tool)
        .arg(flag)
        .arg("--root")
        .arg(root)
        .output()
        .unwrap();
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn failing(name: &str, funcs: &str, gaps: &str, first: &str, src: &str, expect: &str) {
    if !tools_available() {
        return;
    }
    let root = sample(name, funcs, gaps, first, src);
    run(&root, "--write");
    let (ok, err) = run(&root, "--check");
    assert!(!ok, "{name}: the check must fail");
    assert!(err.contains(expect), "{name}: missing {expect:?} in {err}");
}

const SRC: &str = "pub fn alpha() {}\n";

#[test]
fn a_good_sample_passes() {
    if !tools_available() {
        return;
    }
    // Given a complete register, when the check runs after --write, then it passes.
    let root = sample("good", FUNCS, "", "", SRC);
    run(&root, "--write");
    let (ok, err) = run(&root, "--check");
    assert!(ok, "{err}");
}

#[test]
fn a_function_without_an_entry_fails_and_is_named() {
    // Given a new public function with no entry, when the check runs, then it names the function.
    failing(
        "noentry",
        FUNCS,
        "",
        "",
        "pub fn alpha() {}\npub fn beta() {}\n",
        "beta: no entry",
    );
}

#[test]
fn a_gap_name_not_in_first_gaps_fails() {
    // Given an incomplete function in the gap list but not in first-gaps.txt, then the check fails.
    let funcs = FUNCS.replace("direct", "none").replace("p. 1", "missing");
    failing(
        "newgap",
        &funcs,
        "alpha\twhy\n",
        "",
        SRC,
        "alpha: gap name is not in",
    );
}

#[test]
fn an_incomplete_function_must_be_in_the_gap_list() {
    // Given a ref with read none, when the gap list lacks the name, then the check fails.
    let funcs = FUNCS.replace("direct", "none").replace("p. 1", "missing");
    failing(
        "incomplete",
        &funcs,
        "",
        "alpha\n",
        SRC,
        "alpha: is not complete",
    );
}

#[test]
fn a_complete_function_in_the_gap_list_fails() {
    failing(
        "completegap",
        FUNCS,
        "alpha\twhy\n",
        "alpha\n",
        SRC,
        "alpha: is complete",
    );
}

#[test]
fn a_name_not_in_src_fails() {
    let funcs = format!("{FUNCS}\n[\"ghost\"]\nkind = \"same-as\"\nof = \"alpha\"\n");
    failing("ghost", &funcs, "", "", SRC, "ghost: not found in src/");
}

#[test]
fn a_ref_with_no_work_fails() {
    let funcs = FUNCS.replace("\"w1\"", "\"w9\"");
    failing(
        "nowork",
        &funcs,
        "alpha\tx\n",
        "alpha\n",
        SRC,
        "ref names no work: w9",
    );
}

#[test]
fn a_via_ref_without_via_key_fails() {
    let funcs = FUNCS.replace("direct", "via");
    failing("novia", &funcs, "", "", SRC, "via is missing");
}

#[test]
fn a_direct_ref_without_locator_fails() {
    let funcs = FUNCS.replace("p. 1", "missing");
    failing("noloc", &funcs, "", "", SRC, "needs a locator");
}

#[test]
fn a_missing_heading_fails() {
    let funcs = FUNCS.replace("#alpha", "#nothing");
    failing("noheading", &funcs, "", "", SRC, "method section missing");
}

#[test]
fn a_stale_made_file_is_written_not_compared() {
    if !tools_available() {
        return;
    }
    // Given works.bib that differs from --write, then --check writes it and does not fail.
    let root = sample("stale", FUNCS, "", "", SRC);
    run(&root, "--write");
    let path = root.join("docs/bibliography/works.bib");
    fs::write(&path, "stale").unwrap();
    let (ok, err) = run(&root, "--check");
    assert!(ok, "{err}");
    assert_ne!(fs::read_to_string(&path).unwrap(), "stale");
}
