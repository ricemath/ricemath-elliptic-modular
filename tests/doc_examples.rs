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
    assert!(!expected.is_empty());
    assert_eq!(actual, expected);
}
