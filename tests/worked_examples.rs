//! Runs each Rust example from docs/pages/examples.md and checks its displayed output.

use ricemath_elliptic_modular::{Complex, klein_j, nome, parameter_from_nome};

const PAGE: &str = include_str!("../docs/pages/examples.md");

fn block<'a>(text: &'a str, language: &str, index: usize) -> &'a str {
    text.split(&format!("```{language}\n"))
        .nth(index + 1)
        .expect("example block")
        .split("\n```")
        .next()
        .expect("closed example block")
}

fn shown(index: usize) -> &'static str {
    PAGE.split("Printed result:\n\n```text\n")
        .nth(index + 1)
        .expect("printed result")
        .split("\n```")
        .next()
        .expect("closed result block")
}

#[test]
fn rust_examples_run_and_match_printed_results() {
    let length_m = 1.0_f64;
    let gravity_m_s2 = 9.80665_f64;
    let period_s = 4.0 * (length_m / gravity_m_s2).sqrt()
        * ricemath_elliptic_modular::ellipk(0.5).unwrap();
    assert_eq!(format!("period = {period_s:.4} s"), shown(0));

    let m = 0.5_f64;
    let q = nome(m).unwrap();
    let recovered_m = parameter_from_nome(q).unwrap();
    assert_eq!(
        format!("m = {m:.6}, q = {q:.6}, recovered m = {recovered_m:.6}"),
        shown(1)
    );

    let j = klein_j(Complex::new(0.0_f64, 1.0)).unwrap();
    assert_eq!(format!("j(i) = {:.3} + {:.3}i", j.re, j.im), shown(2));
}

#[test]
fn each_python_example_matches_its_rust_inputs_and_output() {
    let rust = block(PAGE, "rust", 0);
    let python = block(PAGE, "python", 0);
    assert!(rust.contains("ellipk(m)"));
    assert!(python.contains("ellipk(m)"));
    let length_m = 1.0_f64;
    let gravity_m_s2 = 9.80665_f64;
    let period_s = 4.0 * (length_m / gravity_m_s2).sqrt()
        * ricemath_elliptic_modular::ellipk(0.5).unwrap();
    let python_period = format!("period = {:.4} s", period_s);
    assert_eq!(python_period, shown(0));

    let rust = block(PAGE, "rust", 1);
    let python = block(PAGE, "python", 1);
    assert!(rust.contains("nome(m)?"));
    assert!(python.contains("nome(m)"));
    let m = 0.5_f64;
    let q = nome(m).unwrap();
    let recovered_m = parameter_from_nome(q).unwrap();
    assert_eq!(
        format!("m = {m:.6}, q = {q:.6}, recovered m = {recovered_m:.6}"),
        shown(1)
    );

    let rust = block(PAGE, "rust", 2);
    let python = block(PAGE, "python", 2);
    assert!(rust.contains("klein_j(tau)?"));
    assert!(python.contains("klein_j(tau)"));
    let j = klein_j(Complex::new(0.0_f64, 1.0)).unwrap();
    assert_eq!(format!("j(i) = {:.3} + {:.3}i", j.re, j.im), shown(2));
}

#[test]
fn page_has_three_complete_examples_from_distinct_function_groups() {
    assert_eq!(PAGE.matches("\n## ").count(), 3);
    assert!(PAGE.contains("ellipk(m)"));
    assert!(PAGE.contains("parameter_from_nome(q)"));
    assert!(PAGE.contains("klein_j(tau)"));
    assert_eq!(PAGE.matches("```rust\n").count(), 3);
    assert_eq!(PAGE.matches("```python\n").count(), 3);
    assert_eq!(PAGE.matches("Printed result:").count(), 3);
}
