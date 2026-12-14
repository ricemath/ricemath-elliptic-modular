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
        .unwrap_or("")
        .split("\n## ")
        .next()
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
    let mut actual = Vec::new();
    for line in index.lines() {
        if let Some(row) = line.strip_prefix("| [`") {
            actual.push(row.split('`').next().unwrap());
        }
    }
    expected.sort_unstable();
    actual.sort_unstable();
    assert_ne!(expected, Vec::<&str>::new());
    assert_eq!(actual, expected);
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
            .expect("each example must have an adjacent output block")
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
    // Given each guide block, when running its exact text, then its assertions succeed.
    let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/guide");
    let mut guide_count = 0;
    for entry in std::fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        if path.extension() != Some(std::ffi::OsStr::new("md")) {
            continue;
        }
        let guide = std::fs::read_to_string(&path).unwrap();
        let blocks: Vec<_> = guide.split("```rust\n").skip(1).collect();
        if path.file_stem().unwrap() == "index" {
            assert!(blocks.is_empty(), "index has no examples");
            continue;
        }
        assert_eq!(blocks.len(), 1, "{}: one runnable example", path.display());
        let body = blocks[0].split("```").next().unwrap();
        let name = path
            .file_stem()
            .unwrap()
            .to_str()
            .unwrap()
            .replace('-', "_");
        writeln!(
            source,
            "#[test]\nfn {name}() -> Result<(), ricemath_elliptic_modular::Error> {{\n{body}\n}}"
        )
        .unwrap();
        guide_count += 1;
    }
    assert_eq!(guide_count, 7, "all seven guide examples must run");
    assert_eq!(run_readme_programs(&source), expected);
}

fn readme_libraries() -> Vec<std::path::PathBuf> {
    let executable = std::env::current_exe().unwrap();
    let mut profile = None;
    for path in executable.ancestors() {
        if matches!(
            path.file_name().and_then(std::ffi::OsStr::to_str),
            Some("debug" | "release")
        ) {
            profile = Some(path);
            break;
        }
    }
    let profile = profile.expect("test executable must be in a Cargo profile");
    let mut libraries = Vec::new();
    let mut directories = vec![profile.to_path_buf()];
    while let Some(directory) = directories.pop() {
        for entry in std::fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                directories.push(path);
            } else if path.extension() == Some(std::ffi::OsStr::new("rlib")) {
                libraries.push(path);
            }
        }
    }
    libraries
}

fn run_readme_programs(source: &str) -> String {
    let libraries = readme_libraries();
    let mut library = None;
    for path in &libraries {
        if path
            .file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("libricemath_elliptic_modular-")
        {
            let modified = path.metadata().unwrap().modified().unwrap();
            let newer = match &library {
                Some((_, latest)) => modified > *latest,
                None => true,
            };
            if newer {
                library = Some((path, modified));
            }
        }
    }
    let (library, _) = library.expect("Cargo must build the crate library");
    let directory = std::env::temp_dir().join(format!("ricemath-readme-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let input = directory.join("examples.rs");
    let binary = directory.join(format!("examples{}", std::env::consts::EXE_SUFFIX));
    std::fs::write(&input, source).unwrap();
    let mut command = std::process::Command::new("rustc");
    command
        .arg("--edition=2024")
        .arg(&input)
        .arg("--extern")
        .arg(format!("ricemath_elliptic_modular={}", library.display()))
        .arg("-o")
        .arg(&binary);
    let mut directories = std::collections::BTreeSet::new();
    for path in &libraries {
        directories.insert(path.parent().unwrap());
    }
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
    let compiled = command.arg("--test").output().unwrap();
    assert!(
        compiled.status.success(),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let guide_output = std::process::Command::new(&binary).output().unwrap();
    assert!(
        guide_output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&guide_output.stdout),
        String::from_utf8_lossy(&guide_output.stderr)
    );
    std::fs::remove_dir_all(&directory).unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let printed = String::from_utf8(output.stdout).unwrap();
    printed.replace("\r\n", "\n")
}

#[test]
fn readme_and_guide_links_resolve() {
    // Given README and guides, when following local links, then every target exists in the repository.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut pages = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension() == Some(std::ffi::OsStr::new("md")) {
            pages.push(path);
        }
    }
    let repository = root.canonicalize().unwrap();
    for page in pages {
        let text = std::fs::read_to_string(&page).unwrap();
        for link in text.split("](").skip(1) {
            let target = link.split(')').next().unwrap();
            if let Some(anchor) = target.strip_prefix('#') {
                let mut found = false;
                for line in text.lines() {
                    if let Some(heading) = line.strip_prefix("### ") {
                        found |= heading.to_lowercase().replace("::", "") == anchor;
                    }
                }
                assert!(found, "{}: missing anchor {anchor}", page.display());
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
            assert!(
                resolved.exists(),
                "{}: broken link {target}",
                page.display()
            );
            let resolved = resolved.canonicalize().unwrap();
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
    for line in groups.lines() {
        if !line.starts_with("- [") {
            continue;
        }
        let page = line.split("/blob/main/docs/guide/").nth(1).unwrap();
        let page = page.split(')').next().unwrap();
        assert!(root.join("docs/guide").join(page).is_file(), "{page}");
        assert!(index.contains(&format!("]({page})")), "{page}");
        assert!(questions.contains(&format!("]({page})")), "{page}");
        count += 1;
    }
    assert!(count > 0, "README must list task groups");
}
