//! Checks of the release workflows: every program a job calls is installed in an earlier step of
//! the job, every `LIB_` name that is used is defined, and the tag check of the CPAN publish job
//! compares the same version form on both sides.
//!
//! The folder `.github/workflows` is not in the unpacked crate file: then each test prints a
//! message and passes. When the folder is there, a missing or wrong file fails.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn workflows_dir() -> Option<PathBuf> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if dir.is_dir() {
        Some(dir)
    } else {
        eprintln!("no .github/workflows folder here: check skipped");
        None
    }
}

fn read_all(dir: &Path) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for entry in fs::read_dir(dir).expect("read workflows folder") {
        let path = entry.expect("entry").path();
        if path.extension().is_some_and(|e| e == "yml") {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            out.push((name, fs::read_to_string(&path).expect("read workflow")));
        }
    }
    out.sort();
    out
}

/// Splits the text of the `jobs:` section into (job name, job text).
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line.starts_with("jobs:") {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        let is_name = line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
            && !line.trim_start().starts_with('#');
        if is_name {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

fn lib_names_used(text: &str) -> Vec<String> {
    let mut names = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while let Some(pos) = text[i..].find("LIB_") {
        let start = i + pos;
        let before_ok =
            start == 0 || !(bytes[start - 1].is_ascii_alphanumeric() || bytes[start - 1] == b'_');
        let mut end = start;
        while end < bytes.len()
            && (bytes[end].is_ascii_uppercase()
                || bytes[end].is_ascii_digit()
                || bytes[end] == b'_')
        {
            end += 1;
        }
        let name = &text[start..end];
        let defined_here = text[end..].starts_with(':');
        if before_ok && !defined_here && !names.iter().any(|n| n == name) {
            names.push(name.to_string());
        }
        i = end.max(start + 4);
    }
    names
}

/// Returns the `LIB_` names that are used and not defined (a definition is `LIB_X:` as a key).
fn undefined_lib_names(text: &str) -> Vec<String> {
    lib_names_used(text)
        .into_iter()
        .filter(|n| {
            !text
                .lines()
                .any(|l| l.trim_start().starts_with(&format!("{n}:")))
        })
        .collect()
}

fn first_call(job: &str, program: &str) -> Option<usize> {
    let mut offset = 0;
    for line in job.lines() {
        let t = line.trim_start();
        let is_text = t.starts_with('#') || t.starts_with("- name:") || t.starts_with("name:");
        if !is_text {
            for word in line.split(|c: char| c.is_whitespace() || "|&;(\"'$".contains(c)) {
                if word == program {
                    return Some(offset);
                }
            }
        }
        offset += line.len() + 1;
    }
    None
}

fn check_job(job: &str) -> Vec<String> {
    let mut faults = Vec::new();
    if let Some(call) = first_call(job, "cpanm") {
        let install = job.find("apt-get install -y cpanminus");
        if install.is_none_or(|p| p > call) {
            faults.push("cpanm is called and not installed in an earlier step".to_string());
        }
        if !job.contains("PERL5LIB=$HOME/perl5/lib/perl5\" >> \"$GITHUB_ENV\"") {
            faults.push("cpanm job does not put PERL5LIB in GITHUB_ENV".to_string());
        }
    }
    if let Some(call) = first_call(job, "pytest").or_else(|| job.find("-m pytest")) {
        let install = job
            .find("pip install")
            .filter(|_| job.contains("pytest\n") || job.contains("pytest "))
            .and_then(|_| {
                job.lines()
                    .scan(0, |o, l| {
                        let s = *o;
                        *o += l.len() + 1;
                        Some((s, l))
                    })
                    .find(|(_, l)| l.contains("pip install") && l.contains("pytest"))
                    .map(|(s, _)| s)
            });
        if install.is_none_or(|p| p > call) {
            faults.push("pytest is called and not installed in an earlier step".to_string());
        }
    }
    for program in ["javac", "java", "mvn"] {
        if first_call(job, program).is_some() && !job.contains("actions/setup-java@") {
            faults.push(format!(
                "{program} is called and the job has no setup-java step"
            ));
        }
    }
    faults
}

#[test]
fn every_lib_name_that_is_used_is_defined() {
    let Some(dir) = workflows_dir() else { return };
    for (name, text) in read_all(&dir) {
        let missing = undefined_lib_names(&text);
        assert!(missing.is_empty(), "{name}: undefined names {missing:?}");
    }
}

#[test]
fn undefined_lib_name_is_named() {
    let text =
        "env:\n  LIB_A: 1\njobs:\n  x:\n    steps:\n      - run: echo \"$LIB_A $LIB_B ${LIB_C}\"\n";
    assert_eq!(
        undefined_lib_names(text),
        vec!["LIB_B".to_string(), "LIB_C".to_string()]
    );
}

#[test]
fn every_job_installs_what_it_calls() {
    let Some(dir) = workflows_dir() else { return };
    for (name, text) in read_all(&dir) {
        for (job, body) in jobs(&text) {
            let faults = check_job(&body);
            assert!(faults.is_empty(), "{name} job {job}: {faults:?}");
        }
    }
}

#[test]
fn job_check_finds_the_faults() {
    assert_eq!(
        check_job("    steps:\n      - run: cpanm --notest X\n").len(),
        2
    );
    assert_eq!(
        check_job("    steps:\n      - run: python -m pytest -q\n").len(),
        1
    );
    assert_eq!(
        check_job("    steps:\n      - run: mvn -B deploy\n").len(),
        1
    );
    let ok = "    steps:\n      - uses: actions/setup-java@abc # v5\n      - run: mvn -B deploy\n";
    assert_eq!(check_job(ok), Vec::<String>::new());
}

fn step_run_text(workflow: &str, step_name: &str) -> String {
    let marker = format!("- name: {step_name}");
    let start = workflow.find(&marker).expect("step is in the workflow");
    let rest = &workflow[start..];
    let run =
        rest.find("        run: |\n").expect("step has a run block") + "        run: |\n".len();
    let mut out = String::new();
    for line in rest[run..].lines() {
        if let Some(body) = line.strip_prefix("          ") {
            out.push_str(body);
            out.push('\n');
        } else if line.trim().is_empty() {
            out.push('\n');
        } else {
            break;
        }
    }
    out
}

fn run_tag_check(script: &str, tag: &str, tarball: &str) -> bool {
    let tmp = std::env::temp_dir().join(format!(
        "wf-tag-{}-{}",
        std::process::id(),
        tag.replace('/', "_")
    ));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(tmp.join("dist")).unwrap();
    fs::create_dir_all(tmp.join("bin")).unwrap();
    fs::write(tmp.join("dist").join(tarball), "").unwrap();
    fs::write(tmp.join("bin/curl"), "#!/bin/sh\nprintf 404\n").unwrap();
    fs::write(tmp.join("out"), "").unwrap();
    let path = format!(
        "{}:{}",
        tmp.join("bin").display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let status = Command::new("bash")
        .arg("-c")
        .arg(format!("chmod +x bin/curl; {script}"))
        .current_dir(&tmp)
        .env("PATH", path)
        .env("GITHUB_REF_NAME", tag)
        .env("GITHUB_OUTPUT", tmp.join("out"))
        .status();
    let _ = fs::remove_dir_all(&tmp);
    if let Ok(s) = status {
        s.success()
    } else {
        eprintln!("bash not found: check skipped");
        true
    }
}

#[test]
fn cpan_tag_check_compares_the_version_with_and_without_v() {
    let Some(dir) = workflows_dir() else { return };
    let text = fs::read_to_string(dir.join("cpan.yml")).expect("cpan.yml is there");
    let script = step_run_text(&text, "Check the tag version and skip existing releases");
    for tarball in [
        "Math-RiceMath-EllipticModular-0.2.0.tar.gz",
        "Math-RiceMath-EllipticModular-v0.2.0.tar.gz",
    ] {
        assert!(
            run_tag_check(&script, "v0.2.0", tarball),
            "v0.2.0 with {tarball}"
        );
        assert!(
            run_tag_check(&script, "perl-v0.2.0", tarball),
            "perl-v0.2.0 with {tarball}"
        );
        assert!(
            !run_tag_check(&script, "v0.2.1", tarball),
            "v0.2.1 with {tarball}"
        );
    }
}
