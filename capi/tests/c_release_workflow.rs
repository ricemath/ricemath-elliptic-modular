//! Offline contracts for the C archive workflow and its user documentation.
use std::{fs, path::Path};

const RELEASE_IF: &str = "    if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/c-v'))";
const TARGETS: [&str; 5] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
];

fn workflow() -> std::io::Result<String> {
    fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../.github/workflows/c-release.yml"),
    )
}

fn check_pins(text: &str) -> bool {
    let actions: Vec<_> = text
        .lines()
        .filter_map(|line| {
            let trimmed = line.trim();
            trimmed
                .strip_prefix("- ")
                .unwrap_or(trimmed)
                .strip_prefix("uses: ")
        })
        .collect();
    !actions.is_empty()
        && actions.iter().all(|action| {
            let reference = action.split_whitespace().next().unwrap_or("");
            reference.split_once('@').is_some_and(|(_, sha)| {
                sha.len() == 40 && sha.bytes().all(|byte| byte.is_ascii_hexdigit())
            })
        })
}

fn check_release(text: &str) -> bool {
    let Some((build, release)) = text.split_once("\n  release:\n") else {
        return false;
    };
    !build.contains("gh release")
        && release
            .lines()
            .filter(|line| line.starts_with("    if:"))
            .eq([RELEASE_IF])
        && release.contains("    needs: build\n")
        && release.contains("      contents: write\n")
        && release.contains("GH_TOKEN: ${{ secrets.GITHUB_TOKEN }}")
}

#[test]
fn workflow_builds_five_targets_and_releases_only_tag_pushes() {
    // Given the workflow, when checked offline, then triggers, pins, targets and the release boundary match the contract.
    let text = workflow().unwrap();
    assert!(text.contains("on:\n  push:\n    tags: ['v*', 'c-v*']\n  workflow_dispatch:\n"));
    assert!(text.contains("\npermissions:\n  contents: read\n"));
    assert!(check_pins(&text));
    assert!(check_release(&text));
    for target in TARGETS {
        assert!(
            text.contains(&format!("target: {target}\n")),
            "missing {target}"
        );
    }
    for required in [
        "fail-fast: false",
        "--locked --release --target",
        "-p ricemath-elliptic-modular-capi",
        "capi/include/ricemath_elliptic.h",
        "LICENSE-MIT",
        "LICENSE-APACHE",
        "NOTICE",
        "libricemath_elliptic_modular_capi.so",
        "libricemath_elliptic_modular_capi.dylib",
        "libricemath_elliptic_modular_capi.a",
        "ricemath_elliptic_modular_capi.dll",
        "ricemath_elliptic_modular_capi.dll.lib",
        "ricemath_elliptic_modular_capi.lib",
        "sha256sum -- *.tar.gz *.zip > SHA256SUMS.txt",
        "sha256sum -c SHA256SUMS.txt",
        "gh release view",
        "gh release create",
        "gh release upload",
        "--clobber",
        "tag=${tag#c-}",
        "tag=${tag#v}",
        "test \"$tag\" = \"$version\"",
    ] {
        assert!(text.contains(required), "missing {required}");
    }
}

#[test]
fn checks_reject_manual_release_and_unpinned_actions() {
    // Given unsafe mutations, when checked, then manual release and missing or malformed pins fail.
    let text = workflow().unwrap();
    assert!(check_release(&text));
    for guard in [
        "    if: always()",
        "    if: startsWith(github.ref, 'refs/tags/v')",
        "",
    ] {
        assert!(!check_release(&text.replace(RELEASE_IF, guard)));
    }
    assert!(!check_release(&text.replace("    needs: build\n", "")));
    assert!(check_pins(&text));
    for sha in [
        "3d3c42e5aac5ba805825da76410c181273ba90b1",
        "cf430e030ddbb5b0abf93d22962f4752f3646cd9",
        "9000827ccba6bdab643e8b6fd33ac0654aef8333",
        "0b201ec74fa43914dc39ae48a89fd1d8cb592756",
    ] {
        for reference in ["v7", "", "3d3c42e5aac5ba805825da76410c181273ba90bZ"] {
            assert!(!check_pins(&text.replace(sha, reference)));
        }
    }
}

#[test]
fn prebuilt_documentation_names_archives_targets_and_verification() {
    // Given the C page, when read, then users can select and verify a versioned archive.
    let text =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/c-api.md")).unwrap();
    let section = text
        .split_once("## Prebuilt archives\n")
        .unwrap()
        .1
        .split("\n## ")
        .next()
        .unwrap();
    for required in TARGETS.into_iter().chain([
        "https://github.com/ricemath/ricemath-elliptic-modular/releases",
        "ricemath-elliptic-modular-capi-<version>-<target>",
        ".tar.gz",
        ".zip",
        "sha256sum -c SHA256SUMS.txt",
    ]) {
        assert!(section.contains(required), "missing {required}");
    }
}
