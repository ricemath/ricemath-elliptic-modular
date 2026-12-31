"""Check docs/pages/functions.md and each page with the line <!-- user-page -->; --self-test."""

import pathlib
import re
import sys
import tempfile

BASE = "https://github.com/ricemath/ricemath-elliptic-modular/blob/main/"
LINKS = (
    ("Rust", "README.md"),
    ("Go", "go/README.md"),
    ("Python", "python/README.md"),
    ("JavaScript and TypeScript", "wasm/js/README.md"),
    ("C", "docs/c-api.md"),
    ("R", "r/README.md"),
    ("Perl", "docs/perl.md"),
    ("COBOL", "cobol/README.md"),
    ("Java", "java/README.md"),
    ("Ada", "docs/ada.md"),
    ("Kotlin", "kotlin/README.md"),
    ("Fortran", "fortran/README.md"),
    ("MATLAB and Octave", "docs/matlab.md"),
    ("C# and .NET", "csharp/README.md"),
    ("Excel", "docs/excel.md"),
    ("PHP", "php/README.md"),
    ("Swift", "swift/README.md"),
    ("Visual Basic", "vb/README.md"),
)
LANGUAGES = "**Languages:** " + " | ".join(f"[{n}]({BASE}{p})" for n, p in LINKS)
FOOTER = (
    "---\n**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\nCopyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({BASE}LICENSE-MIT) or the [Apache Licence 2.0]({BASE}LICENSE-APACHE), "
    "at your option.\n\n<!-- user-page -->"
)
MARK = "<!-- user-page -->"
PREP = "<!-- package: in preparation -->"
BANNED = (
    "factory-progress",
    "dev-0",
    "plan.md",
    "mutants",
    "lint standard",
    "fixture",
    "route O",
    "route X",
    "not yet published",
    "not on nuget",
    "not yet on nuget",
    "not on maven central",
    "not yet on maven central",
    "not on npm",
    "not yet on npm",
    "not on cpan",
    "not yet on cpan",
    "not on pypi",
    "not yet on pypi",
    "not on crates.io",
    "not yet on crates.io",
    "not in nuget",
    "not yet in nuget",
    "not in maven central",
    "not yet in maven central",
    "not in npm",
    "not yet in npm",
    "not in cpan",
    "not yet in cpan",
    "not in pypi",
    "not yet in pypi",
    "not in crates.io",
    "not yet in crates.io",
    "names no overlap",
)
LABELS = (
    "**In plain words:**",
    "**Inputs:**",
    "**Result:**",
    "**It fails when:**",
    "**Method:**",
)
PAGES = (
    "README.md",
    "csharp/README.md",
    "python/README.md",
    "wasm/js/README.md",
    "go/README.md",
    "r/README.md",
    "cobol/README.md",
    "fortran/README.md",
    "kotlin/README.md",
    "php/README.md",
    "swift/README.md",
    "vb/README.md",
    "docs/*.md",
    "docs/guide/numbers-with-an-uncertainty.md",
    "docs/pages/*.md",
)
FUNCTIONS = "docs/pages/functions.md"
NO_FUNCTIONS = (
    FUNCTIONS,
    "docs/pages/under-construction.md",
    "docs/guide/numbers-with-an-uncertainty.md",
)
IDENT = r"[A-Za-z_][A-Za-z0-9_]*"


FENCE_OPEN = re.compile(r"```[A-Za-z0-9_+.-]+$")


def fence_faults(rel: str, text: str) -> list[str]:
    """Code blocks close on a line of their own, open no fence inside, and end closed."""
    errors = []
    start = None
    for number, line in enumerate(text.splitlines(), 1):
        s = line.strip()
        if not s.startswith("```"):
            continue
        if start is None:
            start = number
        elif s == "```":
            start = None
        elif FENCE_OPEN.match(s):
            errors.append(
                f"{rel}:{number}: a fence opens inside the block that opened at line {start}"
            )
        else:
            errors.append(
                f"{rel}:{number}: the closing fence has text after it; put it on a line of its own"
            )
            start = None
    if start is not None:
        errors.append(f"{rel}:{start}: the code block does not close")
    return errors


def norm(name: str) -> str:
    """Compare names without case and without underscores."""
    return name.replace("_", "").lower()


def root_functions(root: pathlib.Path) -> list[str]:
    """Return the lower-case names that src/lib.rs re-exports."""
    text = (root / "src/lib.rs").read_text(encoding="utf-8")
    names = set()
    for block in re.findall(r"^pub use [^;]*;", text, re.MULTILINE):
        words = re.findall(IDENT, re.sub(IDENT + "::", "", block.split("use", 1)[1]))
        names |= {w for w in words if w[0].islower()}
    # The tool that writes src/generated/ also writes the documentation of these forms.
    for gen in root.glob("src/**/generated/*.rs"):
        names -= set(re.findall(r"^pub fn (\w+)", gen.read_text(encoding="utf-8"), re.MULTILINE))
    return sorted(names)


def paragraph(body: list[str]) -> str:
    """Return the In plain words paragraph of a section as one line."""
    for i, line in enumerate(body):
        if line.startswith(LABELS[0]):
            parts = [line[len(LABELS[0]) :].strip()]
            for later in body[i + 1 :]:
                if not later.strip():
                    break
                parts.append(later.strip())
            return " ".join(p for p in parts if p)
    return ""


def sections(text: str) -> dict[str, tuple[str, list[str]]]:
    """Map of the normalised name of each ### header to (paragraph, labels found)."""
    found = {}
    lines = text.splitlines()
    for i, line in enumerate(lines):
        if not line.startswith("### "):
            continue
        head = re.split(r"[(\s]", line[4:].replace("`", "").strip())[0]
        body = []
        for later in lines[i + 1 :]:
            if later.startswith("#"):
                break
            body.append(later)
        labels = [x for x in LABELS if any(b.startswith(x) for b in body)]
        found[norm(re.split(r"\.|::", head)[-1])] = (paragraph(body), labels)
    return found


def check_source(root: pathlib.Path, functions: list[str]) -> list[str]:
    """Each root function has a header and all five parts in functions.md."""
    errors = []
    plain = sections((root / FUNCTIONS).read_text(encoding="utf-8"))
    for name in functions:
        words, labels = plain.get(norm(name), ("", []))
        if norm(name) not in plain:
            errors.append(f"{FUNCTIONS}: no ### header for {name}")
        elif not words:
            errors.append(f"{FUNCTIONS}: no In plain words paragraph for {name}")
        errors += [
            f"{FUNCTIONS}: {name} has no {x}"
            for x in LABELS
            if words and x not in labels
        ]
    return errors


def check_page(rel: str, text: str, functions: list[str], plain: dict) -> list[str]:
    """Return the faults of one user page."""
    lines = text.splitlines()
    visible = text.rsplit("\n## Technical notes", 1)[0]
    errors = [
        f"{rel}: the {what} is missing or changed"
        for what, ok in (
            ("Languages line", LANGUAGES in lines),
            ("footer text", FOOTER in text),
        )
        if not ok
    ]
    if (rel in NO_FUNCTIONS) == ("## Release notes" in lines):
        errors.append(
            f"{rel}: ## Release notes must be there, except in the two shared pages"
        )
    errors += [
        f"{rel}: banned text {w!r}" for w in BANNED if w in visible.lower()
    ]
    if rel not in NO_FUNCTIONS and PREP not in lines:
        errors += check_functions(rel, text, functions, plain)
    return errors


def check_functions(
    rel: str, text: str, functions: list[str], plain: dict
) -> list[str]:
    """Each function is documented with the exact plain words, or named as left out."""
    errors = []
    mine = sections(text)
    skipped = set()
    for line in text.splitlines():
        if line.startswith("Not in this language:"):
            skipped |= {norm(w) for w in re.findall(IDENT, line.split(":", 1)[1])}
    for name in functions:
        key = norm(name)
        hit = next((k for k in (key, "new" + key) if k in mine), None)
        if hit is None and key not in skipped:
            errors.append(f"{rel}: no section for {name}")
        elif hit is not None and mine[hit][0] != plain.get(key, ("",))[0]:
            errors.append(
                f"{rel}: the In plain words paragraph of {name} differs from {FUNCTIONS}"
            )
    return errors


def check(root: pathlib.Path) -> list[str]:
    """All faults of the repository at `root`, as `page: fault` lines."""
    if not (root / FUNCTIONS).is_file():
        return [f"{FUNCTIONS}: the file is missing"]
    functions = root_functions(root)
    errors = check_source(root, functions)
    plain = sections((root / FUNCTIONS).read_text(encoding="utf-8"))
    for path in sorted({p for pattern in PAGES for p in root.glob(pattern)}):
        text = path.read_text(encoding="utf-8")
        errors += fence_faults(path.relative_to(root).as_posix(), text)
        if MARK in text.splitlines():
            errors += check_page(
                path.relative_to(root).as_posix(), text, functions, plain
            )
    return errors


def make_tree(root: pathlib.Path, page: str, functions_text: str = "") -> None:
    """Write a small repository for the self-test."""
    (root / "docs/pages").mkdir(parents=True)
    (root / "src").mkdir()
    (root / "src/lib.rs").write_text(
        "pub use a::{rafter_length, ridge_height};\npub use b::tau;"
    )
    part = "**Inputs:** x.\n\n**Result:** y.\n\n**It fails when:** z.\n\n**Method:** w.\n\n"
    sec = "### {0}\n**In plain words:** Tells you the {0}.\n\n" + part
    body = "".join(sec.format(n) for n in ("rafter_length", "ridge_height", "tau"))
    (root / FUNCTIONS).write_text(
        functions_text or f"# t\n\n{LANGUAGES}\n\n{body}{FOOTER}\n"
    )
    (root / "README.md").write_text(page)


def self_test() -> int:
    """Run each fault case once; the good page must pass."""
    plain = "**In plain words:** Tells you the "
    notes = f"## Release notes\n\n### RafterLength\n{plain}rafter_length.\n\n"
    notes += f"### ridgeHeight\n{plain}ridge_height.\n\n"
    good = f"# t\n\n{LANGUAGES}\n\n{notes}Not in this language: tau\n\n{FOOTER}\n"
    cases = (
        ("good page", good, None),
        (
            "missing section",
            good.replace("### ridgeHeight", "### other"),
            "no section for ridge",
        ),
        (
            "changed words",
            good.replace("Tells you the rafter", "Tells you more"),
            "differs",
        ),
        ("missing footer", good.replace("Kevin J. Rice, who", "Kevin, who"), "footer"),
        (
            "banned text",
            good.replace("## Release", "see PLAN.md\n## Release"),
            "banned text",
        ),
        ("missing languages", good.replace("| [Go]", "| [Gone]"), "Languages line"),
        (
            "missing notes",
            good.replace("## Release notes", "## History"),
            "Release notes",
        ),
        (
            "not listed",
            good.replace("Not in this language: tau", ""),
            "no section for tau",
        ),
        (
            "technical notes",
            good.replace(FOOTER, "## Technical notes\nPLAN.md\n" + FOOTER),
            None,
        ),
    )
    prep = good.replace("Not in this language: tau\n\n", "").replace(
        notes, PREP + "\n\nThe X package is in preparation.\n\n## Release notes\n\n"
    )
    cases += (
        ("in preparation page", prep, None),
        ("page without the line", prep.replace(PREP + "\n", ""), "no section for"),
    )
    failed = []
    for label, page, expect in cases:
        with tempfile.TemporaryDirectory() as tmp:
            make_tree(pathlib.Path(tmp), page)
            errors = check(pathlib.Path(tmp))
        found = any(expect in e and e.startswith("README.md") for e in errors)
        if bool(errors) if expect is None else not found:
            failed.append(f"{label}: {errors}")
    registry_page = "The package is not on NuGet yet."
    errors = [
        f"README.md: banned text {word!r}"
        for word in BANNED
        if word in registry_page.lower()
    ]
    if not any("banned text" in e for e in errors):
        failed.append("registry absence wording was accepted")
    with tempfile.TemporaryDirectory() as tmp:
        make_tree(pathlib.Path(tmp), good, "# t\n")
        if not any("no ### header for tau" in e for e in check(pathlib.Path(tmp))):
            failed.append("functions.md without headers was accepted")
    fence_good = "# t\n\n```sh\nmake\n```\n\nThe next sentence.\n\n```ada\nnull;\n```\n"
    fence_bad = (
        ("fence good page", fence_good, None),
        (
            "fence block not closed",
            fence_good.replace("```ada\nnull;\n```\n", "```ada\nnull;\n"),
            "does not close",
        ),
        (
            "fence text after closing",
            fence_good.replace("make\n```\n", "make\n``` Add more\n"),
            "text after it",
        ),
        (
            "fence opens inside block",
            fence_good.replace("make\n```\n", "make\n```ada\n```\n"),
            "opens inside",
        ),
    )
    for label, page, expect in fence_bad:
        errs = fence_faults("README.md", page)
        if bool(errs) if expect is None else not any(expect in e for e in errs):
            failed.append(f"{label}: {errs}")
    bad_registry_page = good.replace(
        "## Release notes",
        "The package is not on NuGet yet.\n\n## Release notes",
    )
    with tempfile.TemporaryDirectory() as tmp:
        make_tree(pathlib.Path(tmp), bad_registry_page, "# t\n")
        errors = check(pathlib.Path(tmp))
    if not any("banned text 'not on nuget'" in e and e.startswith("README.md") for e in errors):
        failed.append(f"registry absence wording was accepted: {errors}")
    sys.stdout.write("\n".join(failed or ["check_pages self-test: ok"]) + "\n")
    return 1 if failed else 0


def main() -> int:
    """Run the self-test or check this repository."""
    if "--self-test" in sys.argv:
        return self_test()
    errors = check(pathlib.Path(__file__).resolve().parent.parent)
    sys.stdout.write(
        "".join(f"check_pages: {e}\n" for e in errors) or "check_pages: ok\n"
    )
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
