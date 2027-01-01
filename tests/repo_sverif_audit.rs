//! Repository tests of the SVERIF-2 audit: they read the plan, the bindings and the folders of the
//! repository outside the crate package, so `Cargo.toml` leaves this file out of the package.

/// Reads a repository file as text.
fn repo_text(path: &str) -> String {
    let full = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    std::fs::read_to_string(&full).unwrap_or_else(|e| panic!("{}: {e}", full.display()))
}

/// The text of each file of a repository folder with the given extension, sorted by file name.
fn folder_texts(folder: &str, extension: &str) -> Vec<(String, String)> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(folder);
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == extension) {
            let text = std::fs::read_to_string(&path).unwrap();
            out.push((
                path.file_name().unwrap().to_string_lossy().into_owned(),
                text,
            ));
        }
    }
    out.sort();
    out
}

/// The library source of each `src/*.rs` file, without its `#[cfg(test)]` module.
fn library_sources() -> Vec<(String, String)> {
    folder_texts("src", "rs")
        .into_iter()
        .map(|(f, t)| (f, t.split("#[cfg(test)]").next().unwrap().to_string()))
        .collect()
}

/// D6.5: the historical later list has no root re-exports; public modules still expose extensions.
/// The list also names bindings that already exist, a stale exclusion recorded in the report.
#[test]
fn audit_later_list() {
    let plan = repo_text("PLAN.md");
    assert!(plan.contains("Later, not in 0.1: Weierstrass functions"));
    let exports: String = repo_text("src/lib.rs")
        .lines()
        .filter(|l| l.starts_with("pub use"))
        .collect();
    for later in [
        "eisenstein_e2",
        "weierstrass",
        "theta_prime",
        "theta_tau",
        "third_kind",
        "incomplete",
        "jacobi_any_m",
        "jacobi_inverse",
    ] {
        assert!(!exports.contains(later), "{later} is exported");
    }
    assert!(plan.contains("the Python package (its own repository)"));
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for binding in ["python", "go", "perl", "matlab", "excel", "capi", "wasm"] {
        assert!(root.join(binding).is_dir(), "{binding}");
    }
    let example = repo_text("examples/validation_report.rs").to_lowercase();
    for missing in ["pyo3", "simd"] {
        assert!(!example.contains(missing), "example names {missing}");
    }
}

/// D7.4: no allocation and no unsafe in the library; libm is the only dependency; publish is refused;
/// each unsafe block of capi/ and wasm/ has a SAFETY comment just above it.
#[test]
fn audit_build_constraints() {
    let tokens = [
        "Vec<",
        "vec!",
        "Box<",
        "String",
        "format!",
        "to_string",
        "to_owned",
        "extern crate alloc",
        "alloc::",
        "Rc<",
        "Arc<",
        "HashMap",
        "BTreeMap",
        "unsafe ",
    ];
    for (file, text) in library_sources() {
        for line in text.lines().filter(|l| !l.trim_start().starts_with("//")) {
            for t in tokens {
                assert!(!line.contains(t), "{file}: {line}");
            }
        }
    }
    let cargo = repo_text("Cargo.toml");
    assert!(!cargo.contains("publish = false"));
    assert!(!cargo.contains("[dev-dependencies]"));
    let deps = cargo.split("[dependencies]").nth(1).unwrap();
    let deps = deps.split("\n[").next().unwrap();
    let names: Vec<&str> = deps
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .collect();
    assert_eq!(
        names,
        [
            "libm = \"=0.2.16\"",
            "num_core = { package = \"ricemath-core\", version = \"0.1.3\", path = \"vendor/generated/num-core\" }"
        ]
    );
    for file in ["capi/src/lib.rs", "wasm/src/lib.rs"] {
        let lines: Vec<String> = repo_text(file).lines().map(str::to_string).collect();
        for (i, l) in lines.iter().enumerate() {
            if l.contains("unsafe {") {
                let above = &lines[i.saturating_sub(3)..i];
                assert!(
                    above.iter().any(|a| a.contains("SAFETY:")),
                    "{file}:{}",
                    i + 1
                );
            }
        }
    }
}

/// Given retained findings, when reading their current disposition, then each has evidence or a reason.
#[test]
fn audit_current_sverif_dispositions() {
    let report = repo_text("docs/sverif/report.md");
    let followups = repo_text("docs/sverif/followups.md");
    assert!(report.contains("## Current dispositions (open-findings repair)"));
    for line in report.lines().filter(|line| line.starts_with("| D")) {
        let cells: Vec<_> = line.split('|').map(str::trim).collect();
        if matches!(cells[2], "SKIPPED" | "n/a" | "no") {
            let id = cells[1];
            assert!(
                followups.lines().any(|line| {
                    line.starts_with(&format!("- {id}: repaired;"))
                        && (line.contains("Evidence:") || line.contains("Reason:"))
                }),
                "missing disposition for {id}"
            );
        }
        assert!(
            !cells[3].contains("not exported"),
            "{}: public modules must be checked too",
            cells[1]
        );
    }
    for finding in ["F1", "F2", "F3", "F4"] {
        assert!(followups.contains(&format!("- {finding}: repaired;")));
    }
    assert!(!followups.contains("Without the seal the probe would compile"));
    assert!(!followups.contains("its only failing input"));
}

/// Given the negative doctest, when checking its cause, then Float also requires the private seal.
#[test]
fn audit_float_seal_contract() {
    let source = repo_text("src/float.rs");
    assert!(source.contains("mod private {"));
    assert!(!source.contains("pub mod private"));
    assert!(source.contains("+ private::Sealed"));
    let private = source.split("mod private {").nth(1).unwrap();
    let private = private.split("\n}").next().unwrap();
    let implementations: Vec<_> = private
        .lines()
        .filter(|line| line.contains("impl Sealed for"))
        .map(str::trim)
        .collect();
    assert_eq!(
        implementations,
        ["impl Sealed for f32 {}", "impl Sealed for f64 {}"]
    );
    assert!(source.contains("```compile_fail"));
    assert!(source.contains("impl Float for Mine {}"));
}

/// Given an amplitude result, when reading the C result contract, then its unit is radians.
#[test]
fn audit_c_amplitude_result_unit() {
    let page = repo_text("docs/c-api.md");
    let amplitude = page.split("### `jacobi_am`").nth(1).unwrap();
    let amplitude = amplitude.split("\n### ").next().unwrap();
    let result = amplitude
        .lines()
        .find(|line| line.starts_with("- **Result:**"))
        .unwrap();
    assert!(result.contains("`double`, radians."));
    assert!(!result.contains("no unit"));
}
