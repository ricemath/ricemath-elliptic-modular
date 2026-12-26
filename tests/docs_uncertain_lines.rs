//! Given the scope table, when functions.md is read, then each function has a line there.
//! Given the language pages, then each key term is spelled the same way.

const SCOPE: &str = include_str!("../docs/uncertainty-scope.md");
const FUNCTIONS: &str = include_str!("../docs/pages/functions.md");
const GUIDE: &str = "docs/guide/numbers-with-an-uncertainty.md";

#[test]
fn each_scope_function_has_a_line_in_functions_md() {
    let mut count = 0;
    for row in SCOPE.lines().filter(|l| l.starts_with("| `")) {
        let cols: Vec<&str> = row.split('|').map(str::trim).collect();
        if cols.len() < 5 || (cols[2] != "yes" && cols[2] != "no") {
            continue;
        }
        let name = cols[1].trim_matches('`');
        let tag = if cols[2] == "yes" {
            "(in scope)"
        } else {
            "(not in scope)"
        };
        let want = format!("- `{name}` {tag}:");
        assert!(FUNCTIONS.contains(&want), "no line for {name}: {want}");
        if cols[2] == "no" {
            let line = FUNCTIONS.lines().find(|l| l.starts_with(&want)).unwrap();
            assert!(line.contains("plain numbers only"), "{name}");
        }
        count += 1;
    }
    assert!(count > 40);
    assert!(FUNCTIONS.contains("guide/numbers-with-an-uncertainty.md"));
}

#[test]
fn key_terms_are_spelled_the_same_in_language_pages() {
    let root = env!("CARGO_MANIFEST_DIR");
    let pages = [
        "README.md",
        "python/README.md",
        "r/README.md",
        "wasm/js/README.md",
        "go/README.md",
        "cobol/README.md",
        "java/README.md",
        "fortran/README.md",
        "csharp/README.md",
        GUIDE,
        "docs/pages/functions.md",
    ];
    for p in pages {
        let text = std::fs::read_to_string(format!("{root}/{p}")).unwrap();
        assert!(
            text.contains("numbers-with-an-uncertainty") || p == GUIDE,
            "{p}: no guide link"
        );
        // Identifiers such as `NearLimit` or `stdDev` are not prose; only prose spellings count.
        for bad in [
            "near-limit",
            "nearlimit",
            "near limit warning",
            "std-dev",
            "std dev",
            "stddev",
        ] {
            assert!(!text.contains(bad), "{p}: spelling `{bad}` for a key term");
        }
    }
}
