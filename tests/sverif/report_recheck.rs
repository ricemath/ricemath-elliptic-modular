//! Regression checks for the independent recheck's grade and evidence record.

/// Given current findings, when the report ends, then its grade is their lowest grade.
#[test]
fn report_grade_matches_open_findings() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/docs/sverif/report.md"
    ))
    .unwrap();
    let mut worst = 'A';
    for line in text.lines().filter(|line| line.starts_with('F')) {
        if let Some(rest) = line.split("(grade ").nth(1) {
            let grade = rest.chars().next().unwrap();
            assert!(matches!(grade, 'A' | 'B' | 'C' | 'D' | 'F'));
            if rest.contains(", open") {
                worst = worst.max(grade);
            }
        }
    }
    let last = text.lines().last().unwrap();
    let fields: Vec<_> = last.split_whitespace().collect();
    assert_eq!(fields.len(), 4, "final grade must include date and base");
    assert_eq!(fields[0], "SVERIF:");
    assert_eq!(fields[1], worst.to_string());
    assert_eq!(fields[2], "2027-01-01");
    assert_eq!(fields[3], "228ded13c4155eeb06851971065b929137a8363b");
}
