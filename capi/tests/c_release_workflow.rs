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
        "LIB_CAPI_PACKAGE: ricemath-elliptic-modular-capi\n",
        "LIB_CAPI_FILE: ricemath_elliptic_modular_capi\n",
        "LIB_HEADER: ricemath_elliptic.h\n",
        "-p \"$LIB_CAPI_PACKAGE\"",
        "capi/include/\"$LIB_HEADER\"",
        "LICENSE-MIT",
        "LICENSE-APACHE",
        "NOTICE",
        "${LIB_CAPI_FILE}.dll.lib",
        "shared: so\n",
        "shared: dylib\n",
        "shared: dll\n",
        "sha256sum *.tar.gz *.zip > SHA256SUMS.txt",
        "sha256sum -c SHA256SUMS.txt",
        "gh release view",
        "gh release create",
        "gh release upload",
        "--clobber",
        "tag_version=\"${GITHUB_REF_NAME#c-}\"",
        "test \"${tag_version#v}\" = \"$version\"",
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

#[test]
fn workflow_has_ten_matrix_entries_with_levels_and_ten_archive_count() {
    // Given the workflow, when read, then it has 10 entries, the level flags and the count 10.
    let text = workflow().unwrap();
    let build = text.split_once("\n  release:\n").unwrap().0;
    assert_eq!(build.matches("\n          - target: ").count(), 10);
    assert_eq!(build.matches("            level: baseline\n").count(), 6);
    for level in ["x86-64-v3", "x86-64-v4"] {
        assert_eq!(
            build
                .matches(&format!("            level: {level}\n"))
                .count(),
            2
        );
    }
    assert!(
        build.contains(
            "          - target: aarch64-pc-windows-msvc\n            os: windows-11-arm\n"
        )
    );
    assert!(text.contains("RUSTFLAGS=\"-C target-cpu=$LEVEL -C target-feature=-fma\""));
    assert!(!text.contains("target-cpu=native"));
    assert!(text.contains("-arch=$arch -host_arch=$arch"));
    assert!(text.contains("Microsoft.VisualStudio.Component.VC.Tools.ARM64"));
    assert!(text.contains("-eq 10"));
    assert!(!text.contains("-eq 5"));
    assert!(text.contains("built and not run"));
    assert!(text.contains("RICEMATH_ELLIPTIC_MODULAR_LIB"));
    assert!(text.contains("test_fixture_rows_replay and ctypes"));
}

#[test]
fn documentation_table_lists_ten_archives_with_normal_first() {
    // Given the C page, when read, then the normal archive comes first and the level text is there.
    let text =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/c-api.md")).unwrap();
    let section = text
        .split_once("## Prebuilt archives\n")
        .unwrap()
        .1
        .split("\n## ")
        .next()
        .unwrap();
    let rows: Vec<_> = section
        .lines()
        .filter(|l| l.starts_with("| Normal") || l.starts_with("| Processor"))
        .collect();
    assert_eq!(rows.len(), 10);
    assert!(rows[0].starts_with("| Normal, recommended"));
    assert!(rows[0].contains("x86_64-unknown-linux-gnu"));
    assert!(section.contains("aarch64-pc-windows-msvc"));
    assert!(section.contains("/lib64/ld-linux-x86-64.so.2 --help"));
    assert!(section.contains("x86-64-v3") && section.contains("x86-64-v4"));
}
