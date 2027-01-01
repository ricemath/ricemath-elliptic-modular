//! Acceptance checks for approachable public Rustdoc and integrated function pages.

use std::{fs, path::Path};

mod tool_present;
use tool_present::tool_present;

fn sources(dir: &Path, found: &mut Vec<std::path::PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        // Generated forms inherit the Rustdoc of their plain function.
        if path.file_name().is_some_and(|name| name == "generated") {
            continue;
        }
        if path.is_dir() {
            sources(&path, found);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            found.push(path);
        }
    }
}

#[test]
fn public_function_rustdoc_coverage() {
    // Given public functions, when reading Rustdoc, then explain purpose, use and connections.
    let mut paths = Vec::new();
    sources(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut paths,
    );
    let mut checked = 0;
    for path in paths {
        let source = fs::read_to_string(&path).unwrap();
        let source = if path.ends_with("float.rs") {
            source.split("macro_rules!").next().unwrap()
        } else {
            &source
        };
        let mut docs = String::new();
        for (index, line) in source.lines().enumerate() {
            let line = line.trim();
            if let Some(text) = line.strip_prefix("///") {
                docs.push_str(text.trim_start());
                docs.push('\n');
                continue;
            }
            if line.starts_with("#[") {
                continue;
            }
            let public = line.starts_with("pub fn ") || line.starts_with("pub const fn ");
            let trait_method = path.ends_with("float.rs") && line.starts_with("fn ");
            if (public || trait_method) && !line.contains('$') {
                let at = format!("{}:{}", path.display(), index + 1);
                let opening = docs.split("\n\n").next().unwrap_or("");
                assert!(
                    opening.contains("Use "),
                    "{at}: explain when to use it in the opening"
                );
                let related = docs
                    .split_once("# See also\n")
                    .or_else(|| docs.split_once("# How it fits\n"))
                    .unwrap_or_else(|| panic!("{at}: missing related section"))
                    .1;
                assert!(related.contains("[`"), "{at}: missing intra-doc connection");
                assert!(
                    related.contains("https://en.wikipedia.org/wiki/"),
                    "{at}: missing reading aid"
                );
                checked += 1;
            }
            docs.clear();
        }
    }
    assert!(
        checked > 90,
        "include Float methods and macro-generated theta functions"
    );
}

#[test]
fn function_sections_have_detail_and_resolved_connections() {
    // Given every function section, when reading it, then detail and links supplement its facts.
    let page = include_str!("../docs/pages/functions.md");
    let mut anchors = Vec::new();
    for line in page.lines().filter(|line| line.starts_with('#')) {
        let text = line
            .trim_start_matches('#')
            .trim()
            .to_ascii_lowercase()
            .replace("::", "")
            .replace(' ', "-");
        let count = anchors.iter().filter(|a: &&String| **a == text).count();
        if count > 0 {
            anchors.push(format!("{text}-{count}"));
        } else {
            anchors.push(text);
        }
    }
    for section in page.split("\n### ").skip(1) {
        let name = section.lines().next().unwrap();
        for label in [
            "In plain words",
            "Inputs",
            "Result",
            "It fails when",
            "Method",
            "More detail",
            "How it fits",
        ] {
            assert!(
                section.contains(&format!("**{label}:**")),
                "{name}: missing {label}"
            );
        }
        let detail = section
            .split("**More detail:** ")
            .nth(1)
            .unwrap()
            .split("\n\n")
            .next()
            .unwrap();
        let sentences = detail.split(". ").count();
        assert!(
            (2..=6).contains(&sentences),
            "{name}: expected two to six sentences"
        );
        let fits = section
            .split("**How it fits:** ")
            .nth(1)
            .unwrap()
            .split("\n\n")
            .next()
            .unwrap();
        assert!(fits.contains("](#"), "{name}: link to another function");
    }
    for target in page.split("](#").skip(1) {
        let target = target.split(')').next().unwrap();
        assert!(anchors.iter().any(|a| a == target), "unresolved #{target}");
    }
}

#[test]
#[ignore = "requires access to English Wikipedia; the repository gate is offline"]
fn wikipedia_destinations_are_existing_english_articles() {
    if !tool_present("python3", "--version") {
        return;
    }
    // Given reading links, when fetched, then each resolves to an English article with a title.
    let script = r#"
import concurrent.futures
import html
import pathlib
import re
import urllib.parse
import urllib.request

root = pathlib.Path('.')
texts = [p.read_text() for p in (root / 'src').rglob('*.rs')]
texts.append((root / 'docs/pages/functions.md').read_text())
# Parentheses are legal inside article names, so match balanced Markdown destinations.
pattern = r'https://en\.wikipedia\.org/wiki/(?:[^\s<>"()]|\([^\s<>"()]*\))+'
urls = sorted(set(re.findall(pattern, '\n'.join(texts))))
assert urls, 'no reading links found'

def check(url):
    request = urllib.request.Request(url, headers={'User-Agent': 'RiceMath-documentation-link-check/0.1'})
    try:
        with urllib.request.urlopen(request, timeout=4) as response:
            assert response.status == 200, response.status
            final = urllib.parse.urlsplit(response.url)
            assert final.hostname == 'en.wikipedia.org', response.url
            assert final.path.startswith('/wiki/'), response.url
            text = response.read(262144).decode('utf-8')
        title = re.search(r'<title[^>]*>(.*?)</title>', text, re.S)
        assert title, 'missing article title'
        title = html.unescape(title[1]).strip()
        assert title.endswith(' - Wikipedia'), title
        assert 'Wikipedia does not have an article' not in text, title
        assert not any(error in title.lower() for error in ('not found', 'error', 'access denied')), title
        print(f'{url} -> {title}')
        return None
    except Exception as error:
        return f'{url}: {error}'

with concurrent.futures.ThreadPoolExecutor(max_workers=12) as pool:
    errors = [error for error in pool.map(check, urls) if error]
for error in errors:
    print(error)
assert not errors, f'{len(errors)} of {len(urls)} reading destinations failed'
print(f'Wikipedia destinations: {len(urls)} existing English articles')
"#;
    let output = std::process::Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run the standard-library link checker");
    print!("{}", String::from_utf8_lossy(&output.stdout));
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn lists_are_complete_and_generated_files_are_current() {
    // Given the module lists, when checked against their sources, then no cell needs a decision.
    let output = std::process::Command::new("python3")
        .args(["-I", "tools/gen_number_forms.py", "--check"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("without a list: none"));
}

#[test]
fn source_readers_exclude_generated_forms_and_keep_handwritten_checks() {
    // Given generated and handwritten forms, when scanned, then only handwritten code needs its own docs.
    let script = r"
import pathlib
import runpy
import tempfile

root = pathlib.Path.cwd()
bibliography = runpy.run_path(str(root / 'tools/bibliography.py'))
lint = runpy.run_path(str(root / 'tools/lint/check_fn_docs.py'))
with tempfile.TemporaryDirectory() as folder:
    repo = pathlib.Path(folder)
    src = repo / 'src'
    (src / 'generated').mkdir(parents=True)
    (src / 'generated/forms.rs').write_text('pub fn generated_ratio() {}\n')
    (src / 'plain.rs').write_text('pub fn handwritten_ratio() {}\npub fn handwritten_f32() {}\n')
    found = bibliography['src_functions'](repo)
    assert set(found) == {'handwritten_ratio', 'handwritten_f32'}, found
    assert lint['main'](repo) == 1, 'handwritten forms still need documentation'
    (src / 'plain.rs').write_text('')
    assert lint['main'](repo) == 0, 'generated forms inherit documentation'
    nested = src / 'curve/generated'
    nested.mkdir(parents=True)
    (nested / 'forms.rs').write_text('pub fn nested_f32() {}\n')
    (src / 'lib.rs').write_text(
        'pub use plain::{plain, handwritten_ratio, handwritten_f32, generated_ratio, nested_f32};\n'
    )
    expected = ['handwritten_f32', 'handwritten_ratio', 'plain']
    pages = runpy.run_path(str(root / 'tools/check_pages.py'))
    assert pages['root_functions'](repo) == expected
    kotlin = runpy.run_path(str(root / 'tools/gen_kotlin.py'))
    kotlin['root_functions'].__globals__.update(ROOT=repo, LIB_RS=src / 'lib.rs')
    assert kotlin['root_functions']() == expected
";
    let output = std::process::Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn remaining_functions_have_measured_forms_or_specific_reasons() {
    // Given the nine requested names, each has a measured form or a specific exclusion.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for (module, names, has_form) in [
        ("curve/lseries", &["euler_factor"][..], true),
        (
            "jacobi_complex",
            &[
                "jacobi_sn_cn_dn_complex",
                "jacobi_sn_complex",
                "jacobi_cn_complex",
                "jacobi_dn_complex",
            ][..],
            true,
        ),
        (
            "uncertain",
            &["round_once", "near_limit", "seam", "require_slope"][..],
            false,
        ),
    ] {
        let list =
            fs::read_to_string(root.join(format!("docs/number-forms/{module}.tsv"))).unwrap();
        for name in names {
            let line = list
                .lines()
                .find(|l| l.starts_with(&format!("{name}\t")))
                .unwrap();
            let fields: Vec<_> = line.split('\t').collect();
            if has_form {
                assert_ne!(fields[3], "-", "{name}: missing measured form");
            } else {
                assert!(fields[8].contains("uncertain:"), "{name}: missing reason");
                assert!(!fields[8].contains("to do"), "{name}: unfinished reason");
            }
        }
    }
}
