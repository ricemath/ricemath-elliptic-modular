//! Repository test: each link of the README and of the guides has a target. README links point at
//! files of the repository outside the crate package, so `Cargo.toml` leaves this file out of the package.

const BASE: &str = "https://github.com/ricemath/ricemath-elliptic-modular/blob/main/";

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
