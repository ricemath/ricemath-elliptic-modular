//! Given the guide docs/guide/numbers-with-an-uncertainty.md, when its Rust examples run,
//! then each printed line equals the output block that follows the example in the page.

use ricemath_elliptic_modular::complete::{ellipk, ellipk_u};
use ricemath_elliptic_modular::uncertain::Measured;

const PAGE: &str = include_str!("../docs/guide/numbers-with-an-uncertainty.md");

/// Return the text blocks that follow the marker `<!-- expected output of NAME -->`.
fn expected(name: &str) -> String {
    let marker = format!("<!-- expected output of {name} -->\n```text\n");
    let start = PAGE.find(&marker).expect("marker in page") + marker.len();
    let end = PAGE[start..].find("\n```").expect("end of block");
    PAGE[start..start + end].to_string()
}

fn run_rust() -> String {
    let mut out = String::new();
    // Plain call.
    let k = ellipk(0.5_f64).unwrap();
    out.push_str(&format!("{k}\n"));
    // Uncertain call.
    let r = ellipk_u(Measured::new(0.5_f64, 0.01).unwrap()).unwrap();
    out.push_str(&format!("{r}\n"));
    // Near the end of the range: a warning, not a failure.
    let n = ellipk_u(Measured::new(0.99_f64, 0.01).unwrap()).unwrap();
    out.push_str(&format!("{n}\n"));
    // Exact input: std_dev is 0.
    let e = ellipk_u(Measured::exact(0.5_f64)).unwrap();
    out.push_str(&format!("{e}"));
    assert_eq!(r.value.to_bits(), k.to_bits());
    out
}

#[test]
fn rust_examples_match_the_page() {
    assert_eq!(run_rust(), expected("rust"));
}

#[test]
fn every_language_prints_the_same_numbers() {
    let rust = expected("rust");
    let mut lines = rust.lines();
    let plain = lines.next().unwrap();
    let uncertain = lines.next().unwrap();
    let value = uncertain.split(" +/- ").next().unwrap();
    assert_eq!(plain, value);
    for lang in ["python", "r", "javascript", "perl", "matlab", "go", "csharp", "java"] {
        let text = expected(lang);
        assert!(text.contains(plain), "{lang} output has the plain value");
    }
}
