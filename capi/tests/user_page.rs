//! Check the C user page against the header and execute its displayed examples.
use core::fmt::Write;
use std::fs;
#[cfg(all(unix, not(target_env = "musl")))]
use std::{path::PathBuf, process::Command};

#[cfg(all(unix, not(target_env = "musl")))]
mod tool_present;
#[cfg(all(unix, not(target_env = "musl")))]
use tool_present::tool_present;

const PAGE: &str = include_str!("../../docs/c-api.md");
const HEADER: &str = include_str!("../include/ricemath_elliptic.h");

#[test]
fn every_public_c_function_has_a_complete_section() {
    // Given the header, when reading the page, then each export has a linked, complete section.
    for declaration in HEADER.lines().filter(|line| line.ends_with(");")) {
        let start = declaration.find("rm_elliptic_").unwrap();
        let name = declaration[start..].split('(').next().unwrap();
        let short = name.strip_prefix("rm_elliptic_").unwrap();
        if short.ends_with("_ratio") || short.ends_with("_i64") {
            // The forms for whole numbers and ratios are in the section "Number types".
            let plain = short.rsplit_once('_').unwrap().0;
            assert!(
                HEADER.contains(&format!("int32_t rm_elliptic_{plain}(")),
                "{name}"
            );
            assert!(PAGE.contains("## Number types"));
            continue;
        }
        let short = short.strip_suffix("_f32").unwrap_or(short);
        let heading = format!("### `{short}`\n");
        let section = PAGE
            .split_once(&heading)
            .unwrap_or_else(|| panic!("missing {heading}"));
        let body = section.1.split("\n#").next().unwrap();
        assert!(PAGE.contains(&format!("[\u{60}{short}\u{60}](#{short})")));
        assert!(body.contains(declaration), "missing declaration {name}");
        let shared = include_str!("../../docs/pages/functions.md");
        let plain = body
            .lines()
            .find_map(|line| line.strip_prefix("**In plain words:** "))
            .unwrap();
        if ![
            "theta_q_max",
            "reduce_max_steps",
            "error_kind",
            "error_kind_name",
            "version",
        ]
        .contains(&short)
        {
            assert!(
                shared.contains(&format!("**In plain words:** {plain}\n")),
                "{short}: plain words differ"
            );
        }
        for label in [
            "In plain words",
            "Call",
            "Inputs",
            "Result",
            "Errors",
            "Example",
            "Method",
        ] {
            assert!(
                body.contains(&format!("**{label}:**")),
                "{name}: missing {label}"
            );
        }
    }
}

#[test]
fn page_sections_and_links_are_ready_for_users() {
    // Given the page, when read in order, then install and examples precede functions and all links are absolute.
    let mut previous = 0;
    for heading in [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Release notes",
        "## Help",
        "## Technical notes",
    ] {
        let position = PAGE.find(heading).unwrap();
        assert!(position > previous);
        previous = position;
    }
    assert!(PAGE.trim_end().ends_with("<!-- user-page -->"));
    for link in PAGE.split("](").skip(1) {
        let target = link.split(')').next().unwrap();
        assert!(
            target.starts_with("https://") || target.starts_with('#'),
            "relative link {target}"
        );
    }
}

fn examples(page: &str) -> Result<Vec<(&str, &str)>, Box<dyn core::error::Error>> {
    page.split("```c\n")
        .skip(1)
        .map(|tail| {
            let (source, rest) = tail.split_once("```\n").ok_or("unclosed C block")?;
            let rest = rest
                .trim_start()
                .strip_prefix("```text\n")
                .ok_or("missing output block")?;
            let (output, _) = rest.split_once("```").ok_or("unclosed output block")?;
            Ok((source, output))
        })
        .collect()
}

#[cfg(all(unix, not(target_env = "musl")))]
fn library_archive() -> Result<PathBuf, Box<dyn core::error::Error>> {
    let executable = std::env::current_exe()?;
    let profile = executable
        .ancestors()
        .find(|path| {
            path.file_name()
                .is_some_and(|name| name == "debug" || name == "release")
        })
        .ok_or("test executable has no build profile directory")?;
    let archive = "libricemath_elliptic_modular_capi.a";
    let mut candidates = vec![profile.join(archive), profile.join("deps").join(archive)];
    let mut folders = vec![profile.join("build")];
    for _ in 0..3 {
        let mut next = Vec::new();
        for folder in folders {
            for entry in fs::read_dir(folder)? {
                let path = entry?.path();
                if path.is_dir() {
                    candidates.push(path.join(archive));
                    next.push(path);
                }
            }
        }
        folders = next;
    }
    candidates
        .into_iter()
        .filter(|path| path.is_file())
        .max_by_key(|path| fs::metadata(path).and_then(|meta| meta.modified()).ok())
        .ok_or_else(|| "C static library was not built".into())
}

#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn every_c_example_prints_the_documented_output() {
    // Given each C block, when compiled and run through the binding, then its output equals the next text block.
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf();
    let directory = std::env::temp_dir().join(format!("ricemath-c-page-{}", std::process::id()));
    fs::create_dir_all(&directory).unwrap();
    let mut source = String::from(
        "#include <stdio.h>\n#include \"ricemath_elliptic.h\"\n#include \"ricemath_elliptic_uncertain.h\"\n",
    );
    let mut expected = String::new();
    let blocks = examples(PAGE).unwrap();
    assert!(blocks.len() > 2);
    for (index, (block, output)) in blocks.iter().enumerate() {
        if block.contains("int main(void)") {
            source.push_str(&block.replace(
                "int main(void)",
                &format!("static int example_{index}(void)"),
            ));
        } else {
            writeln!(
                source,
                "static int example_{index}(void) {{\n{block}\nreturn 0;\n}} "
            )
            .unwrap();
        }
        writeln!(expected, "example {index}:").unwrap();
        expected.push_str(output);
    }
    source.push_str("int main(void) {\n");
    for index in 0..blocks.len() {
        writeln!(source, "puts(\"example {index}:\");").unwrap();
        writeln!(source, "if (example_{index}() != 0) return 1;").unwrap();
    }
    source.push_str("return 0;\n}\n");
    let input = directory.join("examples.c");
    let binary = directory.join("examples");
    fs::write(&input, source).unwrap();
    let library = library_archive().unwrap();
    if !tool_present("cc", "--version") {
        return;
    }
    let compile = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(root.join("capi/include"))
        .arg(&input)
        .arg(library)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&binary)
        .output()
        .unwrap();
    assert!(
        compile.status.success(),
        "{}",
        String::from_utf8_lossy(&compile.stderr)
    );
    let run = Command::new(binary).output().unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(String::from_utf8(run.stdout).unwrap(), expected);
    fs::remove_dir_all(directory).unwrap();
}
