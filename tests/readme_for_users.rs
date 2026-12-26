//! Checks that README.md, the crates.io page, is written for users of the crate.

const README: &str = include_str!("../README.md");

fn heading_position(heading: &str) -> usize {
    README
        .lines()
        .scan(0usize, |offset, line| {
            let start = *offset;
            *offset += line.len() + 1;
            Some((start, line))
        })
        .find(|(_, line)| *line == heading)
        .map_or_else(
            || panic!("README must have the heading {heading}"),
            |(start, _)| start,
        )
}

#[test]
fn readme_starts_with_the_crate_name() {
    // Given the README, when reading its first line, then it is the crate name heading.
    assert_eq!(README.lines().next(), Some("# ricemath-elliptic-modular"));
}

#[test]
fn readme_has_the_sections_in_order() {
    // Given the README, when finding the main headings, then they follow the user order.
    let order = [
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
    let mut previous = 0;
    for heading in order {
        let start = heading_position(heading);
        assert!(start >= previous, "{heading} is out of order");
        previous = start;
    }
    assert!(README.contains("cargo add ricemath-elliptic-modular"));
    assert!(!README.contains("## Other languages"));
}

#[test]
fn readme_languages_line_and_description_come_before_install() {
    // Given the README, when reading the text before Install, then the Languages line and a description are there.
    let intro = &README[..heading_position("## Install")];
    let second = intro.lines().nth(2).unwrap_or("");
    assert!(
        second.starts_with("**Languages:** [Rust]("),
        "Languages line"
    );
    let description = intro.lines().nth(4).unwrap_or("");
    assert!(
        description.starts_with("This library calculates"),
        "the paragraph after the Languages line must describe the library"
    );
}

#[test]
fn readme_has_release_notes_with_dates_and_footer() {
    // Given the README, when searching it, then release notes have dates and the footer is whole.
    let notes = &README[heading_position("## Release notes")..];
    assert!(notes.contains("### 0.1.2 (2026-12-14)"));
    assert!(notes.contains("### 0.1.1 (2026-12-08)"));
    assert!(notes.contains("### 0.1.0 (2026-12-07)"));
    assert!(notes.contains("CHANGELOG.md"));
    for needed in [
        "justanyone.com",
        "Copyright (c) 2026 Kevin J. Rice",
        "MIT licence",
        "Apache Licence 2.0",
        "<!-- user-page -->",
    ] {
        assert!(README.contains(needed), "README must contain {needed:?}");
    }
    assert!(!README.contains("Progress"), "no progress table");
}

#[test]
fn readme_has_no_repository_work_text() {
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
        "not yet published",
        "PLAN.md",
    ] {
        assert!(
            !README.contains(forbidden),
            "README must not contain {forbidden:?}"
        );
    }
}

#[test]
fn readme_uncertainty_comes_after_the_plain_call_and_is_short() {
    // Given the README, when finding the first word uncertainty, then it is after the Quick start example.
    let quick = heading_position("## Quick start");
    let first = README
        .to_lowercase()
        .find("uncertain")
        .expect("uncertainty section");
    let plain_call = README
        .find("let k = ellipk(m)?;")
        .expect("plain call example");
    assert!(
        first > quick && first > plain_call,
        "uncertainty before the plain call"
    );
    // Given the uncertainty section, when counting its lines, then there are 5 to 10 and the guide is linked.
    let start = heading_position("## Numbers with an uncertainty");
    let section = README[start..].split("\n## ").next().unwrap_or("");
    let lines = section
        .lines()
        .skip(1)
        .filter(|l| !l.trim().is_empty())
        .count();
    assert!((5..=10).contains(&lines), "{lines} lines");
    assert!(section.contains("docs/guide/numbers-with-an-uncertainty.md"));
}
