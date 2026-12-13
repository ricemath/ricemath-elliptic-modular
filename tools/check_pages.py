#!/usr/bin/env python3
"""Checks the user pages: docs/pages/functions.md and every page with the line <!-- user-page -->.

Standard library only. `--self-test` runs the checks on small pages made in a temporary folder.
"""
import pathlib
import re
import sys
import tempfile

LANGUAGES = '**Languages:** [Rust](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#vb)'
FOOTER = """---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->"""
MARK = "<!-- user-page -->"
BANNED = ("factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture", "route O",
          "route X", "not yet published", "names no overlap")
LABELS = ("**In plain words:**", "**Inputs:**", "**Result:**", "**It fails when:**", "**Method:**")
PAGES = ("README.md", "python/README.md", "wasm/js/README.md", "go/README.md", "docs/*.md", "docs/pages/*.md")
FUNCTIONS = "docs/pages/functions.md"
NO_FUNCTIONS = (FUNCTIONS, "docs/pages/under-construction.md")


def norm(name):
    return name.replace("_", "").lower()


def root_functions(root):
    text = (root / "src/lib.rs").read_text(encoding="utf-8")
    names = set()
    for block in re.findall(r"^pub use [^;]*;", text, re.MULTILINE):
        block = re.sub(r"[A-Za-z_][A-Za-z0-9_]*::", "", block.split("use", 1)[1])
        for word in re.findall(r"[A-Za-z_][A-Za-z0-9_]*", block):
            if word[0].islower():
                names.add(word)
    return sorted(names)


def sections(text):
    """Map of normalised name -> (paragraph, labels found) for each ### header."""
    found = {}
    lines = text.splitlines()
    for i, line in enumerate(lines):
        if not line.startswith("### "):
            continue
        head = re.split(r"[(\s]", line[4:].replace("`", "").strip())[0]
        name = norm(re.split(r"\.|::", head)[-1])
        body = []
        for later in lines[i + 1:]:
            if later.startswith("#"):
                break
            body.append(later)
        paragraph = ""
        for j, b in enumerate(body):
            if b.startswith(LABELS[0]):
                parts = [b[len(LABELS[0]):].strip()]
                for c in body[j + 1:]:
                    if not c.strip():
                        break
                    parts.append(c.strip())
                paragraph = " ".join(p for p in parts if p)
                break
        found[name] = (paragraph, [l for l in LABELS if any(b.startswith(l) for b in body)])
    return found


def technical_cut(text):
    marker = "\n## Technical notes"
    index = text.rfind(marker)
    return text if index < 0 else text[:index]


def check(root):
    errors = []
    functions = root_functions(root)
    source = root / FUNCTIONS
    if not source.is_file():
        return [f"{FUNCTIONS}: the file is missing"]
    plain = sections(source.read_text(encoding="utf-8"))
    for name in functions:
        paragraph, labels = plain.get(norm(name), ("", []))
        if norm(name) not in plain:
            errors.append(f"{FUNCTIONS}: no ### header for {name}")
        elif not paragraph:
            errors.append(f"{FUNCTIONS}: no In plain words paragraph for {name}")
        else:
            for label in LABELS:
                if label not in labels:
                    errors.append(f"{FUNCTIONS}: {name} has no {label}")
    pages = sorted({p for pattern in PAGES for p in root.glob(pattern)})
    for path in pages:
        rel = path.relative_to(root).as_posix()
        text = path.read_text(encoding="utf-8")
        if MARK not in text.splitlines():
            continue
        if LANGUAGES not in text.splitlines():
            errors.append(f"{rel}: the Languages line is missing or changed")
        if FOOTER not in text:
            errors.append(f"{rel}: the footer text is missing or changed")
        has_notes = "## Release notes" in text.splitlines()
        if rel in NO_FUNCTIONS and has_notes:
            errors.append(f"{rel}: must not have ## Release notes")
        if rel not in NO_FUNCTIONS and not has_notes:
            errors.append(f"{rel}: ## Release notes is missing")
        errors += [f"{rel}: banned text {word!r}" for word in BANNED if word in technical_cut(text)]
        if rel in NO_FUNCTIONS:
            continue
        mine = sections(text)
        skipped = set()
        for line in text.splitlines():
            if line.startswith("Not in this language:"):
                skipped |= {norm(w) for w in re.findall(r"[A-Za-z_][A-Za-z0-9_]*", line.split(":", 1)[1])}
        for name in functions:
            key = norm(name)
            hit = key if key in mine else "new" + key if "new" + key in mine else None
            if hit is None:
                if key not in skipped:
                    errors.append(f"{rel}: no section for {name}")
            elif mine[hit][0] != plain.get(key, ("",))[0]:
                errors.append(f"{rel}: the In plain words paragraph of {name} differs from {FUNCTIONS}")
    return errors


def self_test():
    def make(root, page, functions_text=None):
        (root / "src").mkdir(parents=True)
        (root / "docs/pages").mkdir(parents=True)
        (root / "src/lib.rs").write_text("pub use a::{rafter_length, Thing, ridge_height};\npub use b::tau;\n")
        sec = "### {}\n**In plain words:** Tells you the {}.\n\n**Inputs:** x.\n\n**Result:** y.\n\n**It fails when:** z.\n\n**Method:** w.\n\n"
        body = "".join(sec.format(n, n) for n in ("rafter_length", "ridge_height", "tau"))
        (root / FUNCTIONS).write_text(functions_text or f"# t\n\n{LANGUAGES}\n\n{body}{FOOTER}\n")
        (root / "README.md").write_text(page)

    good_body = "## Release notes\n\n### RafterLength\n**In plain words:** Tells you the rafter_length.\n\n### ridgeHeight\n**In plain words:** Tells you the ridge_height.\n\nNot in this language: tau\n\n"
    good = f"# t\n\n{LANGUAGES}\n\n{good_body}{FOOTER}\n"
    cases = [
        ("good page", good, None),
        ("missing section", good.replace("### ridgeHeight", "### other"), "no section for ridge_height"),
        ("changed words", good.replace("Tells you the rafter_length", "Tells you more"), "differs"),
        ("missing footer", good.replace("Kevin J. Rice, who", "Kevin, who"), "footer"),
        ("banned text", good.replace("\n## Release notes", "\nsee PLAN.md\n## Release notes"), "banned text 'PLAN.md'"),
        ("missing languages", good.replace("| [Go]", "| [Gone]"), "Languages line"),
        ("missing release notes", good.replace("## Release notes", "## History"), "Release notes"),
        ("not in this language", good.replace("Not in this language: tau", ""), "no section for tau"),
        ("technical notes", good.replace(FOOTER, "## Technical notes\n\nsee PLAN.md\n\n" + FOOTER), None),
    ]
    failed = []
    for label, page, expect in cases:
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            make(root, page)
            errors = check(root)
            ok = (not errors) if expect is None else any(expect in e and e.startswith("README.md") for e in errors)
            if not ok:
                failed.append(f"{label}: {errors}")
    with tempfile.TemporaryDirectory() as tmp:
        root = pathlib.Path(tmp)
        make(root, good, "# t\n")
        if not any("no ### header for tau" in e for e in check(root)):
            failed.append("functions.md without headers was accepted")
    if failed:
        print("check_pages self-test FAILED:\n" + "\n".join(failed))
        return 1
    print("check_pages self-test: ok")
    return 0


def main():
    if "--self-test" in sys.argv:
        return self_test()
    root = pathlib.Path(__file__).resolve().parent.parent
    errors = check(root)
    for error in errors:
        print(f"check_pages: {error}")
    if not errors:
        print("check_pages: ok")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
