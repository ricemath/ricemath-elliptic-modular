//! Given the guide docs/guide/numbers-with-an-uncertainty.md, when its Rust examples run,
//! then each printed line equals the output block that follows the example in the page.

use ricemath_elliptic_modular::complete::{ellipk, ellipk_u};
use ricemath_elliptic_modular::uncertain::Measured;

fn page() -> Option<String> {
    let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/guide");
    if !directory.is_dir() {
        eprintln!("guide uncertainty: no docs/guide folder in this package; check skipped");
        return None;
    }
    Some(
        std::fs::read_to_string(directory.join("numbers-with-an-uncertainty.md"))
            .expect("uncertainty guide must exist in the repository"),
    )
}

/// Return the text blocks that follow the marker `<!-- expected output of NAME -->`.
fn expected(page: &str, name: &str) -> String {
    let marker = format!("<!-- expected output of {name} -->\n```text\n");
    let start = page.find(&marker).expect("marker in page") + marker.len();
    let end = page[start..].find("\n```").expect("end of block");
    page[start..start + end].to_string()
}

fn run_rust() -> String {
    // Plain call.
    let k = ellipk(0.5_f64).unwrap();
    // Uncertain call.
    let r = ellipk_u(Measured::new(0.5_f64, 0.01).unwrap()).unwrap();
    // Near the end of the range: a warning, not a failure.
    let n = ellipk_u(Measured::new(0.99_f64, 0.01).unwrap()).unwrap();
    // Exact input: std_dev is 0.
    let e = ellipk_u(Measured::exact(0.5_f64)).unwrap();
    assert_eq!(r.value.to_bits(), k.to_bits());
    format!("{k}\n{r}\n{n}\n{e}")
}

#[test]
fn rust_examples_match_the_page() {
    let Some(page) = page() else { return };
    assert_eq!(run_rust(), expected(&page, "rust"));
}

#[test]
fn every_language_prints_the_same_numbers() {
    let Some(page) = page() else { return };
    let rust = expected(&page, "rust");
    let mut lines = rust.lines();
    let plain = lines.next().unwrap();
    let uncertain = lines.next().unwrap();
    let (value, std_dev) = uncertain.split_once(" +/- ").unwrap();
    assert_eq!(plain, value);
    // The languages that print fewer digits give the first 8 digits of each number.
    let value8 = &value[..8];
    let std8 = &std_dev[..9];
    for lang in [
        "python",
        "r",
        "javascript",
        "perl",
        "matlab",
        "go",
        "csharp",
        "java",
        "fortran",
        "ada",
        "cobol",
        "c",
        "excel",
    ] {
        let text = expected(&page, lang);
        assert!(text.contains(value8), "{lang}: value");
        assert!(text.contains(std8), "{lang}: std_dev");
    }
}

#[test]
fn page_has_the_required_sections() {
    let Some(page) = page() else { return };
    let heads: Vec<&str> = page.lines().filter(|l| l.starts_with("## ")).collect();
    assert_eq!(heads[1], "## Without uncertainty nothing changes");
    for need in [
        "near_limit",
        "larger +/-",
        "unavailable",
        "Correlated inputs",
        "first order",
    ] {
        assert!(page.contains(need), "{need}");
    }
}
