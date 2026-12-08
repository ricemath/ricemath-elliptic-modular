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
fn readme_has_install_example_and_citations_in_order() {
    // Given the README, when finding the main headings, then Install, Example and Citations follow in order.
    let install = heading_position("## Install");
    let example = heading_position("## Example");
    let citations = heading_position("## Citations and licence");
    assert!(install < example, "## Install must come before ## Example");
    assert!(
        example < citations,
        "## Example must come before ## Citations and licence"
    );
    assert!(README.contains("cargo add ricemath-elliptic-modular"));
}

#[test]
fn readme_intro_describes_the_crate_before_install() {
    // Given the README, when reading the text after the title, then a description comes before Install.
    let intro = &README[..heading_position("## Install")];
    let first_paragraph = intro.lines().nth(2).unwrap_or("");
    assert!(
        first_paragraph.starts_with("This crate calculates"),
        "the paragraph after the title must describe the crate"
    );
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
    ] {
        assert!(
            !README.contains(forbidden),
            "README must not contain {forbidden:?}"
        );
    }
}

#[test]
fn readme_other_languages_follow_the_example() {
    // Given the README, when it has an Other languages section, then that section comes after Example.
    if README.lines().any(|line| line == "## Other languages") {
        assert!(heading_position("## Example") < heading_position("## Other languages"));
    }
}

#[test]
fn readme_other_languages_have_status_and_document() {
    // Given each language header, when reading its text, then it has a status and a link to its document.
    let languages = [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (Office add-in)", "docs/excel.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ];
    let section_start = heading_position("## Other languages");
    let mut previous = section_start;
    for (heading, document) in languages {
        let start = heading_position(heading);
        assert!(start > previous, "{heading} is out of order");
        previous = start;
        let body = README[start + heading.len()..]
            .split("\n#")
            .next()
            .unwrap_or("");
        assert!(
            body.contains("Status: complete, not yet published.")
                || body.contains("Status: partial."),
            "{heading} must have a status"
        );
        assert!(
            body.contains(&format!("See [{document}]({document}).")),
            "{heading} must link {document}"
        );
    }
    assert!(previous < heading_position("## Citations and licence"));
}
