//! Given/When/Then checks for the supplemental plain-language function page.

use std::fs;
use std::path::Path;
use std::process::Command;

const NAMES: [&str; 6] = [
    "point_count_work_len",
    "is_prime",
    "theta1_tau",
    "theta2_tau",
    "theta3_tau",
    "theta4_tau",
];

#[test]
fn given_six_functions_when_reading_the_page_then_each_has_a_short_distinct_explanation() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/check_plain_words.py").is_file() {
        eprintln!("SKIP: the crate package has no tools folder");
        return;
    }
    let page = fs::read_to_string(root.join("docs/pages/plain-words/part-1.md")).unwrap();
    assert!(page.starts_with("# In plain words, part 1\n"));
    assert!(page.contains("[functions.md](../functions.md)"));
    let sections: Vec<_> = page.split("\n### ").skip(1).collect();
    assert_eq!(sections.len(), NAMES.len());
    let mut texts = Vec::new();
    for (section, expected) in sections.iter().zip(NAMES) {
        let (name, body) = section.split_once('\n').unwrap();
        assert_eq!(name, expected);
        let text = body.trim().strip_prefix("**In plain words:** ").unwrap();
        assert!(!text.contains('\n'), "{name}: one paragraph");
        assert!(text.split_whitespace().count() <= 45, "{name}: word limit");
        assert!(text.ends_with('.'), "{name}: complete sentences");
        assert!(
            (2..=3).contains(&text.matches('.').count()),
            "{name}: two or three short sentences"
        );
        assert!(
            ["Tells ", "Gives ", "Finds ", "Counts ", "Answers "]
                .iter()
                .any(|verb| text.starts_with(verb)),
            "{name}: start with what the reader gets"
        );
        assert!(text.contains(". Use it when ") || text.contains(". Use it in "));
        assert!(
            text.chars()
                .all(|c| c.is_ascii_alphabetic() || c.is_ascii_whitespace() || ",.-".contains(c)),
            "{name}: plain words without mathematical notation or numeric examples"
        );
        assert!(!text.to_lowercase().contains("compliant"));
        assert!(!texts.contains(&text), "{name}: distinct text");
        texts.push(text);
    }
}

#[test]
fn given_function_pages_when_checked_then_missing_empty_copied_and_repeated_texts_are_rejected() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/check_plain_words.py").is_file() {
        eprintln!("SKIP: the crate package has no tools folder");
        return;
    }
    // The checker runs its temporary-directory negative cases before checking the pages.
    let output = Command::new("python3")
        .args(["-I", "tools/check_plain_words.py"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .starts_with("check_plain_words: ok, ")
    );
}

#[test]
fn given_gate_parts_when_loaded_then_the_plain_words_checker_is_registered() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/check_plain_words.py").is_file() {
        eprintln!("SKIP: the crate package has no tools folder");
        return;
    }
    let part = fs::read_to_string(root.join("tools/gate.d/96-plain-words.sh")).unwrap();
    assert!(
        part.lines()
            .any(|line| line == "python3 -I tools/check_plain_words.py")
    );
    let gate = fs::read_to_string(root.join("tools/gate.sh")).unwrap();
    assert!(gate.contains("for part in tools/gate.d/[0-9][0-9]-*.sh; do"));
    assert!(gate.contains("(. \"./$part\")"));
}
