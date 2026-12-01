//! Runnable README examples and checks that the README covers the root function API.

#[test]
fn readme_function_index_matches_root_exports() {
    // Given the root exports, when reading the index, then every function has one row.
    let source = include_str!("../src/lib.rs");
    let readme = include_str!("../README.md");
    let index = readme
        .split("## Find a function")
        .nth(1)
        .and_then(|section| section.split("\n## ").next())
        .unwrap_or("");
    let mut expected = Vec::new();
    for statement in source.split("pub use ").skip(1) {
        let Some(exports) = statement.split(';').next() else {
            continue;
        };
        let Some((_, names)) = exports.split_once("::") else {
            continue;
        };
        for name in names.split([',', '{', '}', '\n']) {
            let name = name.trim();
            if name.starts_with(char::is_lowercase) {
                expected.push(name);
            }
        }
    }
    let mut actual: Vec<_> = index
        .lines()
        .filter_map(|line| line.strip_prefix("| `"))
        .filter_map(|line| line.split('`').next())
        .collect();
    expected.sort_unstable();
    actual.sort_unstable();
    assert_ne!(expected, Vec::<&str>::new());
    assert_eq!(actual, expected);
}

#[test]
fn readme_quick_start_block_1() -> Result<(), ricemath_elliptic_modular::Error> {
    // Given m = 1/2, when computing K and E, then the Legendre relation holds.
    use ricemath_elliptic_modular::{ellipe, ellipk};
    let m = 0.5_f64;
    let k = ellipk(m)?;
    let e = ellipe(m)?;
    let complementary_k = ellipk(1.0 - m)?;
    let complementary_e = ellipe(1.0 - m)?;
    let legendre = e * complementary_k + complementary_e * k - k * complementary_k;
    assert!(k.is_finite());
    assert!(e.is_finite());
    assert!((legendre - core::f64::consts::FRAC_PI_2).abs() < 1e-15);
    Ok(())
}

#[test]
fn readme_rust_blocks_match_runnable_examples() {
    // Given README Rust blocks, when comparing test bodies, then each body is copied verbatim.
    let readme = include_str!("../README.md");
    let tests = include_str!("doc_examples.rs");
    let blocks: Vec<_> = readme.split("```rust\n").skip(1).collect();
    assert_eq!(blocks.len(), 1);
    for block in blocks {
        let body = block.split("```").next().unwrap_or("");
        let mut indented = String::new();
        for line in body.lines() {
            indented.push_str("    ");
            indented.push_str(line);
            indented.push('\n');
        }
        assert!(
            tests.contains(&indented),
            "README example must match its runnable test"
        );
    }
}
