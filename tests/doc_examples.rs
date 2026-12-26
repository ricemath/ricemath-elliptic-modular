//! Runnable README and guide examples, with checks that published blocks match their tests.

// GENERATED-EXAMPLES-START
mod examples {
    use ricemath_elliptic_modular::Error;

    thread_local! {
        pub(crate) static OUT: core::cell::RefCell<String> = const { core::cell::RefCell::new(String::new()) };
    }

    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            $crate::examples::OUT.with(|o| {
                let _ = writeln!(o.borrow_mut(), $($arg)*);
            });
        }};
    }

    pub(crate) fn ellipk() -> Result<(), Error> {
        use ricemath_elliptic_modular::ellipk;
        let k = ellipk(0.5_f64)?;
        println!("{k:.6}");
        Ok(())
    }

    pub(crate) fn ellipe() -> Result<(), Error> {
        use ricemath_elliptic_modular::ellipe;
        let e = ellipe(0.5_f64)?;
        println!("{e:.6}");
        Ok(())
    }

    pub(crate) fn nome() -> Result<(), Error> {
        use ricemath_elliptic_modular::nome;
        let q = nome(0.5_f64)?;
        println!("{q:.6}");
        Ok(())
    }

    pub(crate) fn parameter_from_nome() -> Result<(), Error> {
        use ricemath_elliptic_modular::parameter_from_nome;
        let m = parameter_from_nome(0.1_f64)?;
        println!("{m:.6}");
        Ok(())
    }

    pub(crate) fn jacobi_sn_cn_dn() -> Result<(), Error> {
        use ricemath_elliptic_modular::jacobi_sn_cn_dn;
        let (sn, cn, dn) = jacobi_sn_cn_dn(0.5_f64, 0.5)?;
        println!("{sn:.6} {cn:.6} {dn:.6}");
        Ok(())
    }

    pub(crate) fn jacobi_sn() -> Result<(), Error> {
        use ricemath_elliptic_modular::jacobi_sn;
        let sn = jacobi_sn(0.5_f64, 0.5)?;
        println!("{sn:.6}");
        Ok(())
    }

    pub(crate) fn jacobi_cn() -> Result<(), Error> {
        use ricemath_elliptic_modular::jacobi_cn;
        let cn = jacobi_cn(0.5_f64, 0.5)?;
        println!("{cn:.6}");
        Ok(())
    }

    pub(crate) fn jacobi_dn() -> Result<(), Error> {
        use ricemath_elliptic_modular::jacobi_dn;
        let dn = jacobi_dn(0.5_f64, 0.5)?;
        println!("{dn:.6}");
        Ok(())
    }

    pub(crate) fn jacobi_am() -> Result<(), Error> {
        use ricemath_elliptic_modular::jacobi_am;
        let am = jacobi_am(0.5_f64, 0.5)?;
        println!("{am:.6}");
        Ok(())
    }

    pub(crate) fn jacobi_sn_cn_dn_complex() -> Result<(), Error> {
        use ricemath_elliptic_modular::{Complex, jacobi_sn_cn_dn_complex};
        let z = Complex::new(0.5_f64, 0.25);
        let (sn, cn, dn) = jacobi_sn_cn_dn_complex(z, 0.5)?;
        println!("{:.6} {:.6}", sn.re, sn.im);
        println!("{:.6} {:.6}", cn.re, cn.im);
        println!("{:.6} {:.6}", dn.re, dn.im);
        Ok(())
    }

    pub(crate) fn jacobi_sn_complex() -> Result<(), Error> {
        use ricemath_elliptic_modular::{Complex, jacobi_sn_complex};
        let z = Complex::new(0.5_f64, 0.25);
        let sn = jacobi_sn_complex(z, 0.5)?;
        println!("{:.6} {:.6}", sn.re, sn.im);
        Ok(())
    }

    pub(crate) fn jacobi_cn_complex() -> Result<(), Error> {
        use ricemath_elliptic_modular::{Complex, jacobi_cn_complex};
        let z = Complex::new(0.5_f64, 0.25);
        let cn = jacobi_cn_complex(z, 0.5)?;
        println!("{:.6} {:.6}", cn.re, cn.im);
        Ok(())
    }

    pub(crate) fn jacobi_dn_complex() -> Result<(), Error> {
        use ricemath_elliptic_modular::{Complex, jacobi_dn_complex};
        let z = Complex::new(0.5_f64, 0.25);
        let dn = jacobi_dn_complex(z, 0.5)?;
        println!("{:.6} {:.6}", dn.re, dn.im);
        Ok(())
    }

    pub(crate) fn theta1() -> Result<(), Error> {
        use ricemath_elliptic_modular::{Complex, theta1};
        let z = Complex::new(0.3_f64, 0.0);
        let q = Complex::new(0.2_f64, 0.0);
        let t = theta1(z, q)?;
        println!("{:.6} {:.6}", t.re, t.im);
        Ok(())
    }

    pub(crate) fn theta2() -> Result<(), Error> {
        use ricemath_elliptic_modular::{Complex, theta2};
        let z = Complex::new(0.3_f64, 0.0);
        let q = Complex::new(0.2_f64, 0.0);
        let t = theta2(z, q)?;
        println!("{:.6} {:.6}", t.re, t.im);
        Ok(())
    }

    pub(crate) fn theta3() -> Result<(), Error> {
        use ricemath_elliptic_modular::{Complex, theta3};
        let z = Complex::new(0.3_f64, 0.0);
        let q = Complex::new(0.2_f64, 0.0);
        let t = theta3(z, q)?;
        println!("{:.6} {:.6}", t.re, t.im);
        Ok(())
    }

    pub(crate) fn theta4() -> Result<(), Error> {
        use ricemath_elliptic_modular::{Complex, theta4};
        let z = Complex::new(0.3_f64, 0.0);
        let q = Complex::new(0.2_f64, 0.0);
        let t = theta4(z, q)?;
        println!("{:.6} {:.6}", t.re, t.im);
        Ok(())
    }

    pub(crate) fn reduce_tau() -> Result<(), Error> {
        use ricemath_elliptic_modular::{Complex, reduce_tau};
        let tau = Complex::new(0.3_f64, 0.2);
        let r = reduce_tau(tau)?;
        println!("{:.6} {:.6}", r.tau.re, r.tau.im);
        println!("{} {} {} {} {}", r.a, r.b, r.c, r.d, r.eta_root);
        Ok(())
    }

    pub(crate) fn dedekind_eta() -> Result<(), Error> {
        use ricemath_elliptic_modular::{Complex, dedekind_eta};
        let tau = Complex::new(0.1_f64, 1.2);
        let eta = dedekind_eta(tau)?;
        println!("{:.6} {:.6}", eta.re, eta.im);
        Ok(())
    }

    pub(crate) fn eisenstein_e4() -> Result<(), Error> {
        use ricemath_elliptic_modular::{Complex, eisenstein_e4};
        let tau = Complex::new(0.1_f64, 1.2);
        let e4 = eisenstein_e4(tau)?;
        println!("{:.6} {:.6}", e4.re, e4.im);
        Ok(())
    }

    pub(crate) fn eisenstein_e6() -> Result<(), Error> {
        use ricemath_elliptic_modular::{Complex, eisenstein_e6};
        let tau = Complex::new(0.1_f64, 1.2);
        let e6 = eisenstein_e6(tau)?;
        println!("{:.6} {:.6}", e6.re, e6.im);
        Ok(())
    }

    pub(crate) fn modular_discriminant() -> Result<(), Error> {
        use ricemath_elliptic_modular::{Complex, modular_discriminant};
        let tau = Complex::new(0.1_f64, 1.2);
        let delta = modular_discriminant(tau)?;
        println!("{:.6} {:.6}", delta.re, delta.im);
        Ok(())
    }

    pub(crate) fn klein_j() -> Result<(), Error> {
        use ricemath_elliptic_modular::{Complex, klein_j};
        let j = klein_j(Complex::new(0.0_f64, 1.0))?;
        println!("{:.3} {:.3}", j.re, j.im);
        Ok(())
    }

    // README lines are at most 72 characters, so rustfmt must not rejoin them.
    #[rustfmt::skip]
    pub(crate) mod quick_start_ok {
        use ricemath_elliptic_modular::{ellipe, ellipk};

        fn main() -> Result<(), ricemath_elliptic_modular::Error> {
            let m = 0.5_f64;
            let k = ellipk(m)?;
            let e = ellipe(m)?;
            let complementary_k = ellipk(1.0 - m)?;
            let complementary_e = ellipe(1.0 - m)?;
            let legendre = e * complementary_k + complementary_e * k
                - k * complementary_k;
            println!("K = {k:.6}, E = {e:.6}");
            println!("Legendre relation = {legendre:.6}");
            Ok(())
        }
        pub(crate) fn run() -> Result<(), ricemath_elliptic_modular::Error> {
            main()
        }
    }

    #[rustfmt::skip]
    pub(crate) mod quick_start_err {
        use ricemath_elliptic_modular::{Error, ellipk};

        fn main() {
            match ellipk(1.5_f64) {
                Ok(k) => println!("K = {k}"),
                Err(Error::InvalidInput { name, reason }) => {
                    println!("bad input {name}: {reason}");
                }
                Err(other) => println!("other error: {other}"),
            }
        }
        pub(crate) fn run() {
            main();
        }
    }
}

type Runner = fn() -> Result<(), ricemath_elliptic_modular::Error>;

const EXAMPLES: &[(&str, Runner)] = &[
    ("ellipk", examples::ellipk),
    ("ellipe", examples::ellipe),
    ("nome", examples::nome),
    ("parameter_from_nome", examples::parameter_from_nome),
    ("jacobi_sn_cn_dn", examples::jacobi_sn_cn_dn),
    ("jacobi_sn", examples::jacobi_sn),
    ("jacobi_cn", examples::jacobi_cn),
    ("jacobi_dn", examples::jacobi_dn),
    ("jacobi_am", examples::jacobi_am),
    ("jacobi_sn_cn_dn_complex", examples::jacobi_sn_cn_dn_complex),
    ("jacobi_sn_complex", examples::jacobi_sn_complex),
    ("jacobi_cn_complex", examples::jacobi_cn_complex),
    ("jacobi_dn_complex", examples::jacobi_dn_complex),
    ("theta1", examples::theta1),
    ("theta2", examples::theta2),
    ("theta3", examples::theta3),
    ("theta4", examples::theta4),
    ("reduce_tau", examples::reduce_tau),
    ("dedekind_eta", examples::dedekind_eta),
    ("eisenstein_e4", examples::eisenstein_e4),
    ("eisenstein_e6", examples::eisenstein_e6),
    ("modular_discriminant", examples::modular_discriminant),
    ("klein_j", examples::klein_j),
    ("quick_start_ok", examples::quick_start_ok::run),
    ("quick_start_err", || {
        examples::quick_start_err::run();
        Ok(())
    }),
];
// GENERATED-EXAMPLES-END

const README: &str = include_str!("../README.md");
const TESTS: &str = include_str!("doc_examples.rs");
const BASE: &str = "https://github.com/ricemath/ricemath-elliptic-modular/blob/main/";

/// The code blocks of one language in a text, in order.
fn blocks<'a>(text: &'a str, language: &str) -> Vec<&'a str> {
    let fence = format!("```{language}\n");
    text.split(fence.as_str())
        .skip(1)
        .map(|rest| rest.split("```").next().unwrap_or(""))
        .collect()
}

/// The README text of one function section, or of the Quick start section.
fn readme_part(name: &str) -> &'static str {
    let (start, end) = if name.starts_with("quick_start") {
        ("\n## Quick start\n", "\n## ")
    } else {
        (&*format!("\n### `{name}`\n"), "\n#")
    };
    let rest = README
        .split(start)
        .nth(1)
        .unwrap_or_else(|| panic!("README has no part for {name}"));
    rest.split(end).next().unwrap_or("")
}

/// The Rust block and the printed result that the README shows for one example.
fn shown(name: &str) -> (&'static str, &'static str) {
    let part = readme_part(name);
    let part = if name.starts_with("quick_start") {
        part
    } else {
        part.split("**Example:**").nth(1).expect("an Example label")
    };
    let index = usize::from(name == "quick_start_err");
    let code = blocks(part, "rust")[index];
    let printed = blocks(part, "text")[index];
    (code, printed)
}

fn indented(body: &str) -> String {
    let mut text = String::new();
    for line in body.lines() {
        if !line.is_empty() {
            text.push_str("        ");
        }
        text.push_str(line);
        text.push('\n');
    }
    text
}

#[test]
fn readme_function_index_matches_root_exports() {
    // Given the root exports, when reading the index, then every function has one row with a link.
    let source = include_str!("../src/lib.rs");
    let index = README
        .split("\n## Functions\n")
        .nth(1)
        .and_then(|section| section.split("\n### ").next())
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
        .filter_map(|line| line.strip_prefix("| [`"))
        .filter_map(|line| line.split('`').next())
        .collect();
    expected.sort_unstable();
    actual.sort_unstable();
    assert_ne!(expected, Vec::<&str>::new());
    assert_eq!(actual, expected);
    for name in &expected {
        assert!(index.contains(&format!("](#{name})")), "{name}: no link");
        assert!(
            README.contains(&format!("\n### `{name}`\n")),
            "{name}: no section"
        );
    }
}

#[test]
fn readme_function_sections_have_every_part() {
    // Given each function section, when reading its labels, then all seven parts are there in order.
    let labels = [
        "**In plain words:**",
        "**Call:**",
        "**Inputs:**",
        "**Result:**",
        "**Errors:**",
        "**Example:**",
        "**Method:**",
    ];
    let mut count = 0;
    for (name, _) in EXAMPLES
        .iter()
        .filter(|(n, _)| !n.starts_with("quick_start"))
    {
        let part = readme_part(name);
        let mut from = 0;
        for label in labels {
            let at = part[from..]
                .find(label)
                .unwrap_or_else(|| panic!("{name}: no {label} in order"));
            from += at + label.len();
        }
        let inputs = part
            .split("**Inputs:**")
            .nth(1)
            .and_then(|rest| rest.split("**Result:**").next())
            .unwrap_or("");
        let items: Vec<_> = inputs.lines().filter(|l| l.starts_with("- ")).collect();
        assert!(!items.is_empty(), "{name}: no input item");
        for item in items {
            for field in [": Type: ", " Unit: ", " Meaning: ", " Limits: "] {
                assert!(item.contains(field), "{name}: no {field:?} in {item}");
            }
        }
        count += 1;
    }
    assert_eq!(count, 23);
}

#[test]
fn readme_tables_and_rust_lines_fit_a_narrow_column() {
    // Given README, when measuring its tables and Rust blocks, then no table has
    // four columns and no Rust line is over 72 characters.
    let mut fence = None;
    for line in README.lines() {
        if let Some(language) = line.strip_prefix("```") {
            fence = fence.map_or(Some(language), |_| None);
        } else if fence == Some("rust") {
            assert!(line.chars().count() <= 72, "long Rust line: {line}");
        } else if fence.is_none() && line.starts_with('|') {
            assert!(line.matches('|').count() <= 4, "wide table: {line}");
        }
    }
}

#[test]
fn readme_examples_are_tested_copies() {
    // Given each README Rust example, when comparing with this file, then its body is copied verbatim.
    for (name, _) in EXAMPLES {
        let (code, _) = shown(name);
        assert!(
            TESTS.contains(&indented(code)),
            "{name}: README example differs from its tested copy"
        );
    }
}

#[test]
fn readme_examples_run_and_print_the_shown_result() {
    // Given each README example, when it runs, then its printed result equals the text block after it.
    use core::fmt::Write as _;
    let mut wrong = String::new();
    for (name, run) in EXAMPLES {
        examples::OUT.with(|out| out.borrow_mut().clear());
        run().expect("the example must not fail");
        let printed = examples::OUT.with(|out| out.borrow().clone());
        let (_, shown_text) = shown(name);
        if printed != shown_text {
            let _ = writeln!(wrong, "@@{name}\n{printed}@@");
        }
    }
    assert!(wrong.is_empty(), "printed results differ:\n{wrong}");
}

#[test]
fn readme_and_guide_links_resolve() {
    // Given README and guides, when following links, then every repository link has a target and the rest are page links.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut pages = vec![root.join("README.md")];
    pages.extend(
        std::fs::read_dir(root.join("docs/guide"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "md")),
    );
    let repository = root.canonicalize().unwrap();
    for page in pages {
        let text = std::fs::read_to_string(&page).unwrap();
        let is_readme = page.ends_with("README.md");
        for link in text.split("](").skip(1) {
            let target = link.split(')').next().unwrap().split('#').next().unwrap();
            if is_readme && target.is_empty() {
                continue;
            }
            if is_readme && target.starts_with("https://") {
                if let Some(path) = target.strip_prefix(BASE) {
                    assert!(root.join(path).exists(), "README: broken link {target}");
                }
                continue;
            }
            assert!(!is_readme, "README links must be absolute: {target}");
            if target.starts_with("https://") {
                continue; // the language line and footer of a user page
            }
            let resolved = page.parent().unwrap().join(target);
            let resolved = resolved
                .canonicalize()
                .unwrap_or_else(|_| panic!("{}: broken link {target}", page.display()));
            assert!(resolved.starts_with(&repository), "link leaves repository");
        }
    }
}

#[test]
fn guide_index_covers_readme_task_groups() {
    // Given README task groups, when opening the index, then each has a guide and a question mapping.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let index =
        std::fs::read_to_string(root.join("docs/guide/index.md")).expect("guide index must exist");
    let questions = index.split("## Which function do I need?").nth(1).unwrap();
    let groups = README
        .split("Guides by task:")
        .nth(1)
        .unwrap()
        .split("\n\n")
        .nth(1)
        .unwrap();
    let guide_link = format!("]({BASE}docs/guide/");
    let mut count = 0;
    for line in groups.lines().filter(|line| line.starts_with("- [")) {
        let page = line.split(guide_link.as_str()).nth(1).unwrap();
        let page = page.split(')').next().unwrap();
        assert!(root.join("docs/guide").join(page).is_file(), "{page}");
        assert!(index.contains(&format!("]({page})")), "{page}");
        assert!(questions.contains(&format!("]({page})")), "{page}");
        count += 1;
    }
    assert_eq!(count, 7, "README must list the seven task groups");
}

#[test]
fn guide_rust_blocks_match_runnable_examples() {
    // Given each guide, when comparing its Rust block, then its named test contains the same body.
    let tests = include_str!("doc_examples.rs");
    let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/guide");
    for entry in std::fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "md") {
            continue;
        }
        let page = path.file_stem().unwrap().to_str().unwrap();
        let guide = std::fs::read_to_string(&path).expect("guide must exist");
        let blocks: Vec<_> = guide.split("```rust\n").skip(1).collect();
        if page == "index" {
            assert!(blocks.is_empty(), "index has no examples");
            continue;
        }
        if page == "numbers-with-an-uncertainty" {
            // tests/guide_uncertainty.rs runs the Rust example of this page.
            assert_eq!(blocks.len(), 1, "{page}: one Rust example");
            continue;
        }
        assert_eq!(blocks.len(), 1, "{page}: one runnable example");
        let name = format!("fn {}_block_1()", page.replace('-', "_"));
        let test = tests.split(&name).nth(1).expect("named test must exist");
        let test = test.split("\n}\n").next().unwrap_or("");
        let body = blocks
            .first()
            .expect("one block")
            .split("```")
            .next()
            .unwrap_or("");
        let mut indented = String::new();
        for line in body.lines() {
            indented.push_str("    ");
            indented.push_str(line);
            indented.push('\n');
        }
        assert!(
            test.contains(indented.trim_end()),
            "{page}: example differs from test"
        );
    }
}

#[test]
fn complete_elliptic_integrals_from_parameter_block_1()
-> Result<(), ricemath_elliptic_modular::Error> {
    // Given valid inputs, when evaluating the guide example, then results and endpoint checks succeed.
    use ricemath_elliptic_modular::{Error, ellipe, ellipk};
    let m = 0.5_f64; // Dimensionless parameter, not modulus.
    let k = ellipk(m)?;
    let e = ellipe(m)?;
    println!("m={m}, K={k}, E={e} (all dimensionless)");
    assert!(k.is_finite() && e.is_finite());
    assert!(matches!(ellipk(1.0_f64), Err(Error::NoValue { .. })));
    assert_eq!(ellipe(1.0_f64)?, 1.0);
    Ok(())
}

#[test]
fn elliptic_nome_and_parameter_block_1() -> Result<(), ricemath_elliptic_modular::Error> {
    // Given valid inputs, when evaluating the guide example, then results and endpoint checks succeed.
    use ricemath_elliptic_modular::{nome, parameter_from_nome};
    let m = 0.5_f64; // Dimensionless parameter.
    let q = nome(m)?;
    let recovered_m = parameter_from_nome(q)?;
    println!("m={m}, q={q}, recovered m={recovered_m} (dimensionless)");
    assert!(q > 0.0 && q < 1.0);
    assert_eq!(nome(0.0_f64)?, 0.0);
    assert_eq!(parameter_from_nome(1.0_f64)?, 1.0);
    Ok(())
}

#[test]
fn real_jacobi_elliptic_functions_block_1() -> Result<(), ricemath_elliptic_modular::Error> {
    // Given valid inputs, when evaluating the guide example, then results and endpoint checks succeed.
    use ricemath_elliptic_modular::{jacobi_am, jacobi_sn_cn_dn};
    let u = 1.0_f64; // Dimensionless elliptic argument, not degrees.
    let m = 0.5_f64; // Dimensionless parameter m = k².
    let (sn, cn, dn) = jacobi_sn_cn_dn(u, m)?;
    let amplitude = jacobi_am(u, m)?;
    println!("sn={sn}, cn={cn}, dn={dn} (dimensionless); am={amplitude} rad");
    assert!(sn.is_finite() && cn.is_finite() && dn.is_finite());
    assert_eq!(jacobi_sn_cn_dn(0.0_f64, m)?, (0.0, 1.0, 1.0));
    Ok(())
}

#[test]
fn complex_jacobi_elliptic_functions_block_1() -> Result<(), ricemath_elliptic_modular::Error> {
    // Given valid inputs, when evaluating the guide example, then results and endpoint checks succeed.
    use ricemath_elliptic_modular::{Complex, jacobi_sn_cn_dn_complex};
    let z = Complex::new(1.0_f64, 0.5); // Both parts dimensionless.
    let m = 0.5_f64; // Real, dimensionless parameter.
    let (sn, cn, dn) = jacobi_sn_cn_dn_complex(z, m)?;
    println!("sn={sn:?}, cn={cn:?}, dn={dn:?} (dimensionless)");
    assert!(sn.is_finite() && cn.is_finite() && dn.is_finite());
    let origin = jacobi_sn_cn_dn_complex(Complex::new(0.0_f64, 0.0), m)?;
    assert_eq!(origin, (Complex::zero(), Complex::one(), Complex::one()));
    Ok(())
}

#[test]
fn jacobi_theta_functions_from_nome_block_1() -> Result<(), ricemath_elliptic_modular::Error> {
    // Given valid inputs, when evaluating the guide example, then results and endpoint checks succeed.
    use ricemath_elliptic_modular::{Complex, Error, theta1, theta2, theta3, theta4};
    let z = Complex::new(0.5_f64, 0.0); // Radians.
    let q = Complex::new(0.3_f64, 0.0); // Dimensionless nome.
    let values = [theta1(z, q)?, theta2(z, q)?, theta3(z, q)?, theta4(z, q)?];
    println!("theta1 through theta4 = {values:?} (dimensionless)");
    assert!(values.iter().all(|value| value.is_finite()));
    assert_eq!(theta3(z, Complex::zero())?, Complex::one());
    assert!(matches!(
        theta3(z, Complex::new(0.9, 0.0)),
        Err(Error::Unsupported { .. })
    ));
    Ok(())
}

#[test]
fn reduce_tau_to_fundamental_domain_block_1() -> Result<(), ricemath_elliptic_modular::Error> {
    // Given guide inputs, when evaluating the example, then results and error checks succeed.
    use ricemath_elliptic_modular::{Complex, Error, reduce_tau};
    let tau = Complex::new(0.0_f64, 0.5); // Dimensionless period ratio.
    let reduced = reduce_tau(tau)?;
    let factor = reduced.automorphy_factor(tau); // Use the original tau.
    println!("reduced tau={:?}, c*tau+d={factor:?}", reduced.tau);
    println!(
        "matrix={:?}, eta root index={}",
        (reduced.a, reduced.b, reduced.c, reduced.d),
        reduced.eta_root
    );
    assert_eq!(reduced.tau, Complex::new(0.0, 2.0));
    assert_eq!(reduced.a * reduced.d - reduced.b * reduced.c, 1);
    assert_eq!(factor, tau);
    assert_eq!(reduced.eta_root, 21);
    assert!(matches!(
        reduce_tau(Complex::new(0.0_f64, 0.0)),
        Err(Error::InvalidInput { name: "tau", .. })
    ));
    Ok(())
}

#[test]
fn modular_functions_from_tau_block_1() -> Result<(), ricemath_elliptic_modular::Error> {
    // Given guide inputs, when evaluating the example, then results and error checks succeed.
    use ricemath_elliptic_modular::{
        Complex, Error, dedekind_eta, eisenstein_e4, eisenstein_e6, klein_j, modular_discriminant,
    };
    let tau = Complex::new(0.0_f64, 1.0); // Dimensionless period ratio i.
    let eta = dedekind_eta(tau)?;
    let e4 = eisenstein_e4(tau)?;
    let e6 = eisenstein_e6(tau)?;
    let delta = modular_discriminant(tau)?;
    let j = klein_j(tau)?;
    println!("eta={eta:?}, E4={e4:?}, E6={e6:?}, Delta={delta:?}, j={j:?}");
    assert!(
        [eta, e4, e6, delta, j]
            .iter()
            .all(|value| value.is_finite())
    );
    assert!((j - Complex::from_real(1728.0)).abs() <= 64.0 * f64::EPSILON * 1728.0);
    assert!(e6.abs() <= 64.0 * f64::EPSILON);
    assert!(matches!(
        klein_j(Complex::new(0.0_f32, 40.0)),
        Err(Error::NoValue { .. })
    ));
    Ok(())
}
