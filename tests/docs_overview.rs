//! Checks the overview of docs/pages/functions.md and its drawing.

const PAGE: &str = include_str!("../docs/pages/functions.md");
const SVG: &str = include_str!("../docs/images/function-groups.svg");

fn between<'a>(from: &str, to: &str) -> &'a str {
    let a = PAGE.find(from).expect("start heading");
    let b = a + PAGE[a..].find(to).expect("end heading");
    &PAGE[a..b]
}

#[test]
fn overview_has_tasks_professions_and_topics() {
    // Given the overview, when counting its bullets, then each list is in range.
    let s = between("## In plain words", "## Words to know");
    let list = |head: &str| {
        let a = s.find(head).unwrap() + head.len();
        let rest = &s[a..];
        let end = rest.find("\n\n").unwrap_or(rest.len());
        rest[..end].lines().filter(|l| l.starts_with("- ")).count()
    };
    assert!((3..=8).contains(&list("**What you can do with it:**")));
    assert!((2..=5).contains(&list("**Who uses it:**")));
    assert!(list("**Main topics:**") >= 6);
    // every linked function anchor names a real function heading
    for part in s.split("](#").skip(1) {
        let anchor = part.split(')').next().unwrap();
        let has = PAGE.lines().any(|l| {
            l.starts_with('#')
                && l.trim_start_matches('#')
                    .trim()
                    .to_lowercase()
                    .replace(' ', "-")
                    == anchor.trim_end_matches("-1")
        });
        assert!(has, "anchor {anchor} has no heading");
    }
}

#[test]
fn worked_example_is_correct() {
    // Given the pendulum example, when it is recomputed, then the stated numbers hold.
    let k = ricemath_elliptic_modular::ellipk(0.5_f64).unwrap();
    assert!((k - 1.854_074_677_301_371_7).abs() < 1e-14);
    let g = 9.80665_f64;
    assert!((4.0 * (1.0 / g).sqrt() * k - 2.3682).abs() < 5e-5);
    assert!((2.0 * core::f64::consts::PI * (1.0 / g).sqrt() - 2.0064).abs() < 5e-5);
    assert!(PAGE.contains("1.8540746773013717") && PAGE.contains("2.3682 s"));
}

#[test]
fn glossary_links_and_fit_section_follow() {
    // Given the page, when reading it, then the glossary links to Wikipedia and the map follows.
    let g = between("## Words to know", "## How the parts fit together");
    assert!(g.matches("https://en.wikipedia.org/wiki/").count() >= 12);
    assert!(g.contains("<abbr title="));
    assert!(PAGE.contains("## How the parts fit together"));
    for f in ["ellipk", "nome", "reduce_tau", "jacobi_sn_cn_dn", "klein_j"] {
        assert!(
            between(
                "## How the parts fit together",
                "## Complete elliptic integrals"
            )
            .contains(f)
        );
    }
}

#[test]
fn drawing_is_safe_and_referenced() {
    // Given the drawing, when scanning its markup, then it is small, titled and inert.
    assert!(SVG.len() <= 40 * 1024);
    assert!(SVG.contains("<title") && SVG.contains("<desc"));
    for bad in [
        "<script",
        "onload",
        "onclick",
        "href",
        "@font-face",
        "http://www.w3.org/1999/xlink",
    ] {
        assert!(!SVG.contains(bad), "found {bad}");
    }
    for part in SVG.split("font-size=\"").skip(1) {
        let n: u32 = part.split('"').next().unwrap().parse().unwrap();
        assert!(n >= 12);
    }
    assert!(PAGE.contains("](../images/function-groups.svg)"));
    assert!(PAGE.contains("Illustration, not to scale"));
}
