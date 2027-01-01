//! Coverage of the Excel (Office.js) and Excel XLL folders against the C header.
//!
//! Each folder must offer every function of `capi/include/ricemath_elliptic.h`, or the
//! exception list below names the function with its reason. A folder copy without one of
//! the functions makes the check fail and names the function.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

const HEADER: &str = "capi/include/ricemath_elliptic.h";
const EXCEL_SOURCE: &str = "excel/src/functions.ts";
const XLL_LIST: &str = "excel-xll/src/udf_list.h";

/// Functions that a folder does not offer, with the reason. Each reason is on the function page.
const CURVE_NOTE: &str = "requires exact 64-bit integer inputs, which binary64 worksheet numbers cannot preserve over the full C domain";

const BATCH_NOTE: &str = "requires caller-owned double buffers, lengths and a first-error index; worksheet cells expose the scalar functions instead";

const EXCEPTIONS: &[(&str, &str)] = &[
    (
        "automorphy_factor",
        "needs a Reduced value from reduce_tau (a struct with a, b, c, d and eta_root), which a cell cannot hold",
    ),
    (
        "theta_q_max",
        "returns a library limit, not an elliptic value",
    ),
    (
        "reduce_max_steps",
        "returns a library limit, not an elliptic value",
    ),
    (
        "error_kind",
        "maps an error code to its kind, takes no elliptic input",
    ),
    (
        "error_kind_name",
        "maps an error code to its name, takes no elliptic input",
    ),
    ("ellipk_batch", BATCH_NOTE),
    ("ellipe_batch", BATCH_NOTE),
    ("nome_batch", BATCH_NOTE),
    ("parameter_from_nome_batch", BATCH_NOTE),
    ("curve_add", CURVE_NOTE),
    ("curve_discriminant", CURVE_NOTE),
    ("curve_double", CURVE_NOTE),
    ("curve_is_on_curve", CURVE_NOTE),
    ("curve_is_prime", CURVE_NOTE),
    ("curve_j_invariant", CURVE_NOTE),
    ("curve_j_invariant_fraction", CURVE_NOTE),
    ("curve_neg", CURVE_NOTE),
    ("curve_point_count", CURVE_NOTE),
    ("curve_point_count_bsgs", CURVE_NOTE),
    ("curve_point_count_legendre", CURVE_NOTE),
    ("curve_point_count_work_len", CURVE_NOTE),
    ("curve_scalar_mul", CURVE_NOTE),
    ("euler_factor", CURVE_NOTE),
    ("frobenius_trace", CURVE_NOTE),
    ("l_coefficients", CURVE_NOTE),
    ("l_series", CURVE_NOTE),
    ("l_value_at_1", CURVE_NOTE),
    ("sato_tate_angle", CURVE_NOTE),
    (
        "version",
        "returns the library version string, takes no elliptic input",
    ),
];

const NUMBER_FORMS: [&str; 3] = ["_f32", "_ratio", "_i64"];

/// Names of the plain functions in the C header, without the `rm_elliptic_` prefix.
/// Number forms belong to each language's own task, as documented in the coverage table.
/// A suffix alone does not make a function a form: its plain function must exist.
fn header_names(header: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for line in header.lines() {
        let Some(start) = line.find("rm_elliptic_") else {
            continue;
        };
        let rest = &line[start + "rm_elliptic_".len()..];
        let name: String = rest
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        let after = &rest[name.len()..];
        if after.starts_with('(') && !name.is_empty() {
            names.insert(name);
        }
    }
    names
        .iter()
        .filter(|name| {
            !NUMBER_FORMS.iter().any(|ending| {
                name.strip_suffix(ending)
                    .is_some_and(|plain| names.contains(plain))
            })
        })
        .cloned()
        .collect()
}

/// Names of the Excel functions: `export function NAME(`.
fn excel_names(source: &str) -> BTreeSet<String> {
    source
        .lines()
        .filter_map(|line| line.strip_prefix("export function "))
        .map(|rest| {
            rest.chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect()
        })
        .collect()
}

/// Names of the XLL functions: `UDF(NAME, ...`.
fn xll_names(source: &str) -> BTreeSet<String> {
    source
        .lines()
        .filter_map(|line| line.strip_prefix("UDF("))
        .map(|rest| {
            rest.chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect()
        })
        .collect()
}

/// Returns the header functions that the folder neither offers nor lists as an exception.
fn missing(header: &BTreeSet<String>, folder: &BTreeSet<String>) -> Vec<String> {
    header
        .iter()
        .filter(|name| !folder.contains(*name))
        .filter(|name| !EXCEPTIONS.iter().any(|(exception, _)| exception == name))
        .cloned()
        .collect()
}

/// Returns the exceptions that the folder already offers, so that they are not stale.
///
/// Curve exceptions apply only to the XLL; metadata exceptions apply only to Office.js.
fn stale_exceptions(folder: &BTreeSet<String>, office_js: bool) -> Vec<String> {
    EXCEPTIONS
        .iter()
        .filter(|(name, reason)| {
            if office_js {
                *reason != CURVE_NOTE
            } else {
                !matches!(*name, "theta_q_max" | "reduce_max_steps" | "version")
            }
        })
        .filter(|(name, _)| folder.contains(*name))
        .map(|(name, _)| (*name).to_string())
        .collect()
}

fn read(path: &str) -> String {
    let full = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    fs::read_to_string(&full).unwrap_or_else(|error| panic!("cannot read {path}: {error}"))
}

#[test]
fn excel_folder_offers_every_header_function() {
    let header = header_names(&read(HEADER));
    let folder = excel_names(&read(EXCEL_SOURCE));
    let missing = missing(&header, &folder);
    assert!(missing.is_empty(), "excel/ does not offer: {missing:?}");
    assert!(
        stale_exceptions(&folder, true).is_empty(),
        "excel/ offers an exception: {:?}",
        stale_exceptions(&folder, true)
    );
}

#[test]
fn xll_folder_offers_every_header_function() {
    let header = header_names(&read(HEADER));
    let folder = xll_names(&read(XLL_LIST));
    let missing = missing(&header, &folder);
    assert!(missing.is_empty(), "excel-xll/ does not offer: {missing:?}");
    assert!(
        stale_exceptions(&folder, false).is_empty(),
        "excel-xll/ offers an exception: {:?}",
        stale_exceptions(&folder, false)
    );
}

#[test]
fn copy_without_a_function_fails_and_names_it() {
    let header = header_names(&read(HEADER));
    let mut folder = excel_names(&read(EXCEL_SOURCE));
    assert!(
        folder.remove("eisenstein_e2"),
        "the test needs eisenstein_e2 in the folder"
    );
    let missing = missing(&header, &folder);
    assert_eq!(missing, vec!["eisenstein_e2".to_string()]);
}

#[test]
fn every_exception_has_a_reason() {
    for (name, reason) in EXCEPTIONS {
        assert!(!reason.trim().is_empty(), "exception {name} has no reason");
    }
}

/// Given XLL ABI exclusions, the coverage table names each absent public function.
#[test]
fn xll_technical_exclusions_are_documented() {
    let folder = xll_names(&read(XLL_LIST));
    let coverage = read("docs/language-coverage.md");
    for (name, reason) in EXCEPTIONS {
        if folder.contains(*name) || matches!(*name, "error_kind" | "error_kind_name") {
            continue;
        }
        if *reason == BATCH_NOTE {
            continue; // Buffer adapters have a separate check for both worksheet interfaces.
        }
        let prefix = format!("| excel-xll | {name} | ");
        let row = coverage
            .lines()
            .find(|line| line.starts_with(&prefix))
            .unwrap_or_else(|| panic!("XLL exclusion {name} needs a coverage row"));
        assert!(
            row.contains("record") || row.contains("64-bit integer"),
            "XLL exclusion {name} needs its ABI reason"
        );
    }
    for name in ["theta_q_max", "reduce_max_steps", "version"] {
        assert!(folder.contains(name), "XLL metadata call {name} is absent");
    }
}

/// Given buffer-only adapters, both worksheet interfaces document each exclusion.
#[test]
fn batch_buffer_exclusions_are_documented_and_have_scalar_calls() {
    let coverage = read("docs/language-coverage.md");
    let header = header_names(&read(HEADER));
    for (language, path, folder) in [
        ("excel", "excel/README.md", excel_names(&read(EXCEL_SOURCE))),
        (
            "excel-xll",
            "excel-xll/README.md",
            xll_names(&read(XLL_LIST)),
        ),
    ] {
        let page = read(path);
        for (name, reason) in EXCEPTIONS {
            if *reason != BATCH_NOTE {
                continue;
            }
            assert!(header.contains(*name), "stale buffer exclusion {name}");
            assert!(
                !folder.contains(*name),
                "unnecessary buffer exclusion {name}"
            );
            let scalar = name.strip_suffix("_batch").unwrap();
            assert!(folder.contains(scalar), "{language} lacks scalar {scalar}");
            let prefix = format!("| {language} | {name} | ");
            let row = coverage
                .lines()
                .find(|line| line.starts_with(&prefix))
                .unwrap_or_else(|| panic!("{language} needs a coverage row for {name}"));
            assert!(row.contains("caller-owned") && row.contains("first-error index"));
            assert!(
                page.contains(&format!("`{name}`")),
                "{path} must name {name}"
            );
            assert!(page.contains("caller-owned") && page.contains("first-error index"));
        }
    }
}

/// Given the selected table calls, the benchmark page states each SIMD decision and reason.
#[test]
fn batch_simd_decisions_cover_selected_functions() {
    let page = read("docs/benchmarks.md");
    for name in ["ellipk", "ellipe", "nome", "parameter_from_nome"] {
        let prefix = format!("| `{name}` | ");
        let rows: Vec<_> = page
            .lines()
            .filter(|line| line.starts_with(&prefix))
            .collect();
        let decisions: Vec<_> = rows
            .iter()
            .filter_map(|line| {
                let columns: Vec<_> = line.split('|').map(str::trim).collect();
                (columns.len() == 5).then_some(columns)
            })
            .collect();
        assert_eq!(decisions.len(), 1, "{name} needs one SIMD decision row");
        let row = &decisions[0];
        assert!(matches!(row[2], "Conditional" | "No for the full domain"));
        assert!(
            !row[3].is_empty(),
            "{name} needs its operation-based reason"
        );
    }
    assert!(page.contains("No batch speed was measured in this run."));
}
/// Given form-like suffixes, only names with a declared plain function are deferred.
#[test]
fn number_forms_require_a_plain_header_function() {
    let header = "int32_t rm_elliptic_example(double x);\n\
                  int32_t rm_elliptic_example_f32(float x);\n\
                  int32_t rm_elliptic_example_ratio(rm_ratio x);\n\
                  int32_t rm_elliptic_example_i64(int64_t x);\n\
                  int32_t rm_elliptic_orphan_f32(float x);\n\
                  int32_t rm_elliptic_orphan_ratio(rm_ratio x);\n\
                  int32_t rm_elliptic_orphan_i64(int64_t x);";
    let expected: BTreeSet<String> = ["example", "orphan_f32", "orphan_ratio", "orphan_i64"]
        .into_iter()
        .map(str::to_string)
        .collect();
    assert_eq!(header_names(header), expected);
}

/// Given deferred number forms, both worksheet bindings explain their absence to users.
#[test]
fn deferred_number_forms_have_a_documented_reason() {
    let coverage = read("docs/language-coverage.md");
    for language in ["excel", "excel-xll"] {
        for ending in ["_ratio", "_i64"] {
            let prefix = format!("| {language} | *{ending} | ");
            let row = coverage
                .lines()
                .find(|line| line.starts_with(&prefix))
                .unwrap_or_else(|| panic!("{language} needs a reason for {ending}"));
            assert!(row.contains("The forms of this language come with its own task."));
        }
    }
}
