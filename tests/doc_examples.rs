//! Runnable README and guide examples, with checks that published blocks match their tests.

use core::fmt::Write as _;

#[test]
fn readme_function_index_matches_root_exports() {
    // Given the root exports, when reading the index, then every function has one row.
    let source = include_str!("../src/lib.rs");
    let readme = include_str!("../README.md");
    let index = readme
        .split("## Functions")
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
        .filter_map(|line| line.strip_prefix("| [`"))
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

fn rust_libraries(directory: &std::path::Path, found: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_libraries(&path, found);
        } else if path.extension().is_some_and(|ext| ext == "rlib") {
            found.push(path);
        }
    }
}

#[test]
fn readme_rust_blocks_run_with_printed_results() {
    // Given every README example, when compiling and running its exact text, then stdout matches the next block.
    let readme = include_str!("../README.md");
    let mut source = String::new();
    let mut calls = String::from("fn main() {\n");
    let mut expected = String::new();
    let mut count = 0;
    for (index, block) in readme.split("```rust\n").skip(1).enumerate() {
        let (body, rest) = block.split_once("```\n").unwrap();
        assert!(
            body.contains("fn main()"),
            "example {index} must be a complete program"
        );
        let output = rest
            .strip_prefix("\n```output\n")
            .unwrap_or_else(|| panic!("example {index} must have an adjacent output block"))
            .split("```")
            .next()
            .unwrap();
        write!(
            source,
            "mod example_{index} {{\n{}\n}}\n",
            body.replacen("fn main()", "pub fn run()", 1)
        )
        .unwrap();
        writeln!(
            calls,
            "println!(\"EXAMPLE_{index}\"); example_{index}::run().unwrap();"
        )
        .unwrap();
        write!(expected, "EXAMPLE_{index}\n{output}").unwrap();
        count += 1;
    }
    assert_eq!(count, 26, "two quick starts and 24 function examples");
    calls.push_str("}\n");
    source.push_str(&calls);
    assert_eq!(run_readme_programs(&source), expected);
}

fn run_readme_programs(source: &str) -> String {
    let executable = std::env::current_exe().unwrap();
    let profile = executable
        .ancestors()
        .find(|path| {
            path.file_name()
                .is_some_and(|name| name == "debug" || name == "release")
        })
        .unwrap();
    let mut libraries = Vec::new();
    rust_libraries(profile, &mut libraries);
    let library = libraries
        .iter()
        .filter(|path| {
            path.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("libricemath_elliptic_modular-")
        })
        .max_by_key(|path| path.metadata().unwrap().modified().unwrap())
        .unwrap();
    let directory = std::env::temp_dir().join(format!("ricemath-readme-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let input = directory.join("examples.rs");
    let binary = directory.join(format!("examples{}", std::env::consts::EXE_SUFFIX));
    std::fs::write(&input, source).unwrap();
    let mut command = std::process::Command::new("rustc");
    command
        .arg("--edition=2024")
        .arg("--crate-name=readme_examples")
        .arg(&input)
        .arg("--extern")
        .arg(format!("ricemath_elliptic_modular={}", library.display()))
        .arg("-o")
        .arg(&binary);
    let directories: std::collections::BTreeSet<_> = libraries
        .iter()
        .map(|path| path.parent().unwrap())
        .collect();
    for dependency in directories {
        command
            .arg("-L")
            .arg(format!("dependency={}", dependency.display()));
    }
    let compiled = command.output().unwrap();
    assert!(
        compiled.status.success(),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let output = std::process::Command::new(&binary).output().unwrap();
    std::fs::remove_dir_all(&directory).unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout)
        .unwrap()
        .replace("\r\n", "\n")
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
fn readme_and_guide_links_resolve() {
    // Given README and guides, when following local links, then every target exists in the repository.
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
        for link in text.split("](").skip(1) {
            let target = link.split(')').next().unwrap();
            if let Some(anchor) = target.strip_prefix('#') {
                assert!(
                    text.lines()
                        .filter_map(|line| line.strip_prefix("### "))
                        .any(|heading| heading.to_lowercase().replace("::", "") == anchor),
                    "{}: missing anchor {anchor}",
                    page.display()
                );
                continue;
            }
            let target = target.split('#').next().unwrap();
            let resolved = if let Some(local) = target
                .strip_prefix("https://github.com/ricemath/ricemath-elliptic-modular/blob/main/")
            {
                root.join(local)
            } else if target.starts_with("https://") {
                continue;
            } else {
                page.parent().unwrap().join(target)
            };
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
    let readme = std::fs::read_to_string(root.join("README.md")).unwrap();
    let index =
        std::fs::read_to_string(root.join("docs/guide/index.md")).expect("guide index must exist");
    let questions = index.split("## Which function do I need?").nth(1).unwrap();
    let groups = readme
        .split("## Functions")
        .nth(1)
        .unwrap()
        .split("\n## ")
        .next()
        .unwrap();
    let mut count = 0;
    for line in groups.lines().filter(|line| line.starts_with("- [")) {
        let page = line.split("/blob/main/docs/guide/").nth(1).unwrap();
        let page = page.split(')').next().unwrap();
        assert!(root.join("docs/guide").join(page).is_file(), "{page}");
        assert!(index.contains(&format!("]({page})")), "{page}");
        assert!(questions.contains(&format!("]({page})")), "{page}");
        count += 1;
    }
    assert!(count > 0, "README must list task groups");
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
