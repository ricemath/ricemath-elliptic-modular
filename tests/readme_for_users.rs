//! Checks that README.md, the crates.io page, is written for users of the crate.

const README: &str = include_str!("../README.md");

#[test]
fn readme_sections_follow_user_order() {
    let heading_position = |heading: &str| {
        let offset = README.find(&format!("\n{heading}\n"));
        assert!(offset.is_some(), "README must have the heading {heading}");
        offset.unwrap() + 1
    };
    // Given the README, when reading its first line, then it is the crate name heading.
    assert_eq!(README.lines().next(), Some("# ricemath-elliptic-modular"));
    // Given the README, when reading its sections, then setup precedes functions and help comes last.
    let headings = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ];
    for pair in headings.windows(2) {
        assert!(heading_position(pair[0]) < heading_position(pair[1]));
    }
    assert!(README.contains("cargo add ricemath-elliptic-modular"));

    // Given the README, when reading the introduction, then shared words and Languages precede Install.
    let intro = &README[..heading_position("## Install")];
    let shared = shared_page();
    let description = shared
        .split("This library calculates")
        .nth(1)
        .unwrap()
        .split("\n\n")
        .next()
        .unwrap()
        .trim();
    assert!(intro.contains(description));
    assert!(intro.lines().nth(2).unwrap().starts_with("**Languages:**"));
}

#[test]
fn readme_function_sections_have_complete_contracts() {
    // Given the shared function list, when reading each README section, then all call details are present.
    let shared = shared_page();
    for section in shared.split("\n### ").skip(1) {
        if !section.contains("**In plain words:**") {
            continue;
        }
        let name = section.lines().next().unwrap();
        let heading = format!("### {name}\n");
        let body = README
            .split(&heading)
            .nth(1)
            .expect("each shared function must have a README section")
            .split("\n##")
            .next()
            .unwrap();
        let words = section
            .split("**In plain words:**")
            .nth(1)
            .unwrap()
            .split("\n\n")
            .next()
            .unwrap();
        assert!(
            body.contains(&format!("**In plain words:**{words}")),
            "{name}"
        );
        for label in [
            "**Call:**",
            "**Inputs:**",
            "**Result:**",
            "**Errors:**",
            "**Example:**",
            "**Method:**",
        ] {
            assert!(body.contains(label), "{name}: {label}");
        }
        assert!(
            body.contains("| Name | Type | Unit | Meaning | Limits |"),
            "{name}"
        );
        assert!(body.contains("```output\n"), "{name}");
    }
}

#[test]
fn readme_has_releases_help_and_exact_footer() {
    // Given the README, when reading release notes and the end, then dates, help and the shared footer exist.
    assert!(README.contains("0.1.1 (2026-12-08)"));
    assert!(README.contains("0.1.0 (2026-12-07)"));
    assert!(README.contains("https://github.com/ricemath/ricemath-elliptic-modular/issues"));
    let shared = shared_page();
    let footer = shared.rsplit("\n---\n").next().unwrap();
    assert!(README.ends_with(footer));

    // Given the README, when searching for repository work text, then none of it occurs.
    for forbidden in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
        "PLAN.md",
        "mutants",
        "lint standard",
        "fixture",
        "route O",
        "route X",
        "not yet published",
        "names no overlap",
    ] {
        assert!(
            !README.contains(forbidden),
            "README must not contain {forbidden:?}"
        );
    }
}

fn shared_page() -> String {
    // Packaged tests also run without the shared page, which is outside the crate file list.
    match std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/pages/functions.md"),
    ) {
        Ok(shared) => shared,
        Err(_) => README.to_owned(),
    }
}
