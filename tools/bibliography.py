"""Source register of the public functions: `--write` makes the generated files, `--check` tests them.

Run from any directory: python3 -I tools/bibliography.py --check
An optional `--root DIR` points to another repository root (the tests use a small sample).
Standard library only. The register is in docs/bibliography/ (see its README.md).
"""

from __future__ import annotations

import argparse
import re
import sys
import tomllib
from pathlib import Path

KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
READ = {"direct", "via", "none"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
RANK = {"none": 0, "via": 1, "direct": 2}
WORDS = {"direct": "read directly", "via": "read through another work", "none": "not read yet"}
FN = re.compile(r"^(\s*)pub\s+(?:const\s+)?fn\s+(\w+)")
IMPL = re.compile(r"^impl(?:<[^>]*>)?\s+(\w+)")
README_MARK = "<!-- bibliography-line -->"


def src_functions(root: Path) -> dict[str, tuple[Path, int]]:
    """Public functions of src/: name -> (file, 0-based line). Methods are `Type::name`."""
    found: dict[str, tuple[Path, int]] = {}
    for path in sorted((root / "src").rglob("*.rs")):
        owner = None
        for number, line in enumerate(path.read_text().split("\n")):
            if line.startswith("#[cfg(test)]"):
                break
            match = IMPL.match(line)
            if match:
                owner = None if re.match(r"impl.*\sfor\s", line) else match.group(1)
            elif line.startswith("}"):
                owner = None
            match = FN.match(line)
            if match and (not match.group(1) or owner):
                name = f"{owner}::{match.group(2)}" if match.group(1) else match.group(2)
                found[name] = (path, number)
    return found


def load(root: Path):
    reg = root / "docs" / "bibliography"
    works = tomllib.loads((reg / "works.toml").read_text()) if (reg / "works.toml").exists() else {}
    funcs = (
        tomllib.loads((reg / "functions.toml").read_text())
        if (reg / "functions.toml").exists()
        else {}
    )
    gaps = {}
    path = root / "docs" / "missing-citations.txt"
    for line in path.read_text().splitlines() if path.exists() else []:
        if line.strip():
            name, _, reason = line.partition("\t")
            gaps[name] = reason
    path = reg / "first-gaps.txt"
    first = set(path.read_text().split()) if path.exists() else set()
    return works, funcs, gaps, first


def slug(heading: str) -> str:
    return re.sub(r"[^\w\- ]", "", heading.strip().lower().replace("`", "")).replace(" ", "-")


def headings(root: Path, file: str) -> set[str] | None:
    path = root / file
    if not path.exists():
        return None
    return {slug(m.group(1)) for m in re.finditer(r"^#+\s+(.*)$", path.read_text(), re.MULTILINE)}


def is_complete(name, funcs) -> bool:
    entry = funcs.get(name)
    if not entry:
        return False
    kind = entry.get("kind")
    if kind in ("definition", "derived"):
        return True
    if kind == "same-as":
        return entry.get("of") in funcs and entry["of"] != name and is_complete(entry["of"], funcs)
    return any(
        r.get("read") in ("direct", "via") and r.get("locator", "missing") not in ("", "missing")
        for r in entry.get("refs", [])
    )


def spec_citations(root: Path):
    """Yield (file, work, read) for each spec citation that carries a `work:` key."""
    for path in sorted((root / "spec").glob("*.yaml")):
        work = read = None
        for line in (*path.read_text().splitlines(), "  - end"):
            if line.startswith("  - "):
                if work:
                    yield path.name, work, read
                work = read = None
            m = re.match(r"\s+work:\s*(\S+)", line)
            work = m.group(1).strip("\"'") if m else work
            m = re.match(r"\s+read:\s*(\S+)", line)
            read = m.group(1).strip("\"'") if m else read


def missing_entries(src, funcs, gaps) -> list[str]:
    errors = []
    for name in sorted(src):
        covered = name in funcs or f"{name.split('::')[0]}::*" in funcs
        if not covered and name not in gaps:
            errors.append(
                f'{name}: no entry; add ["{name}"] to docs/bibliography/functions.toml or a line to docs/missing-citations.txt'
            )
    return errors


def method_errors(root: Path, name, entry) -> list[str]:
    method = entry.get("method", "")
    file, _, heading = method.partition("#")
    found = headings(root, file) if method else None
    if found is None or heading not in found:
        return [
            f'{name}: method section missing; write docs/methods/<module>.md with the heading and set method = "docs/methods/<module>.md#<heading>"'
        ]
    return []


def ref_errors(name, entry, works) -> list[str]:
    errors = []
    for ref in entry.get("refs", []):
        if ref.get("work") not in works:
            errors.append(
                f"{name}: ref names no work: {ref.get('work')}; add it to docs/bibliography/works.toml"
            )
        read = ref.get("read")
        if read not in READ or ref.get("role") not in ROLES:
            errors.append(f"{name}: ref needs read in {sorted(READ)} and role in {sorted(ROLES)}")
        if read == "via" and ref.get("via") not in works:
            errors.append(
                f"{name}: via is missing or names no work; write via = <key of the work that was read>"
            )
        if read in ("direct", "via") and ref.get("locator", "missing") in ("", "missing"):
            errors.append(f"{name}: a {read} ref needs a locator (equation, page or section)")
    return errors


def entry_errors(root: Path, src, works, funcs, gaps) -> list[str]:
    errors = []
    types = {n.split("::")[0] for n in src if "::" in n}
    for name in sorted(funcs):
        entry = funcs[name]
        if not (name in src or (name.endswith("::*") and name[:-3] in types)):
            errors.append(f"{name}: not found in src/; remove the entry or fix the name")
            continue
        if entry.get("kind") not in KINDS:
            errors.append(f"{name}: kind must be one of {sorted(KINDS)}")
        if entry.get("kind") == "same-as":
            if entry.get("of") not in funcs:
                errors.append(f"{name}: same-as needs `of` = the name of an entry")
        else:
            errors += method_errors(root, name, entry)
        errors += ref_errors(name, entry, works)
        complete = is_complete(name, funcs)
        if complete and name in gaps:
            errors.append(f"{name}: is complete; remove it from docs/missing-citations.txt")
        if not complete and name not in gaps and not name.endswith("::*"):
            errors.append(
                f'{name}: is not complete; add "{name}<TAB>reason" to docs/missing-citations.txt'
            )
    return errors


def gap_errors(src, gaps, first) -> list[str]:
    errors = []
    for name in sorted(gaps):
        if name not in first:
            errors.append(
                f"{name}: gap name is not in docs/bibliography/first-gaps.txt (the list only gets shorter)"
            )
        if name not in src:
            errors.append(f"{name}: gap name not found in src/")
    return errors


def spec_errors(root: Path, works, funcs) -> list[str]:
    errors = []
    for file, work, read in spec_citations(root):
        regs = [
            r["read"] for f in funcs.values() for r in f.get("refs", []) if r.get("work") == work
        ]
        if work not in works:
            errors.append(f"spec/{file}: work {work} is not in works.toml")
        elif read in RANK and regs and RANK[read] > max(RANK[x] for x in regs):
            errors.append(f"spec/{file}: read {read} says more than the register for {work}")
    return errors


def check(root: Path) -> list[str]:
    works, funcs, gaps, first = load(root)
    src = src_functions(root)
    errors = missing_entries(src, funcs, gaps)
    errors += entry_errors(root, src, works, funcs, gaps)
    errors += gap_errors(src, gaps, first)
    errors += spec_errors(root, works, funcs)
    for path, text in generated(root, works, funcs, src).items():
        old = path.read_text() if path.exists() else None
        if old != text:
            errors.append(
                f"{path.relative_to(root)}: differs from `--write`; run python3 -I tools/bibliography.py --write"
            )
    return errors


def users(funcs) -> dict[str, list[tuple[str, str]]]:
    out: dict[str, list[tuple[str, str]]] = {}
    for name, entry in sorted(funcs.items()):
        for ref in entry.get("refs", []):
            out.setdefault(ref.get("work"), []).append((name, ref.get("read", "none")))
    return out


def bib(works) -> str:
    kinds = {"paper": "article", "book": "book", "report": "techreport", "web": "misc"}
    lines = []
    for key in sorted(works):
        w = works[key]
        lines.extend(
            (
                f"@{kinds.get(w['kind'], 'misc')}{{{key},",
                "  author = {" + " and ".join(w.get("authors", [])) + "},",
            )
        )
        for field in (
            "title",
            "year",
            "container",
            "volume",
            "issue",
            "pages",
            "publisher",
            "edition",
            "doi",
            "url",
        ):
            if field in w:
                name = (
                    "journal" if field == "container" else "number" if field == "issue" else field
                )
                lines.append(f"  {name} = {{{w[field]}}},")
        lines.append("}\n")
    return "\n".join(lines)


def page(works, funcs) -> str:
    use = users(funcs)
    lines = [
        "# Bibliography",
        "",
        "Generated by `tools/bibliography.py --write`. Do not edit by hand.",
        "",
    ]
    for key in sorted(works):
        w = works[key]
        where = ", ".join(str(w.get(k)) for k in ("container", "volume", "pages") if w.get(k))
        lines += [
            f"## {key}",
            "",
            f"{'; '.join(w.get('authors', []))} ({w.get('year', 'n.d.')}). {w.get('title')}. {where}".rstrip(
                ". "
            )
            + ".",
        ]
        if w.get("doi"):
            lines.append(f"DOI: {w['doi']}.")
        lines.extend((f"Publication data checked: {w.get('checked', 'no')}.", ""))
        for name, read in use.get(key, []):
            lines.append(f"- `{name}`: {WORDS[read]}")
        if not use.get(key):
            lines.append("- no function uses this work yet")
        lines.append("")
    return "\n".join(lines)


def refs_block(name, funcs) -> list[str]:
    entry = funcs[name]
    out = ["///", "/// # References", "///"]
    if entry["kind"] == "same-as":
        out.append(f"/// - Same method as [`{entry['of'].split('::')[-1]}`]; see its references.")
        return out
    if entry.get("method"):
        out.append(f"/// - Method: `{entry['method']}`")
    for ref in entry.get("refs", []):
        loc = ref.get("locator", "missing")
        loc = re.sub(r"(https?://[^\s,;]+)", r"<\1>", loc)
        loc = re.sub(r"(?<![\w`])(\d+(?:\.\d+)*_\d+)", r"`\1`", loc)
        out.append(f"/// - `{ref['work']}` ({ref['role']}), locator: {loc}; {WORDS[ref['read']]}.")
    return out


def rewrite_rs(text: str, edits: dict[int, list[str]]) -> str:
    lines = text.split("\n")
    for number in sorted(edits, reverse=True):
        top = number
        while top > 0 and lines[top - 1].lstrip().startswith("#["):
            top -= 1
        end = top
        start = end
        while start > 0 and lines[start - 1].lstrip().startswith("///"):
            start -= 1
        if start == end:
            continue
        indent = lines[end][: len(lines[end]) - len(lines[end].lstrip())]
        for i in range(start, end):
            if lines[i].strip() == "/// # References":
                start2 = i - 1 if lines[i - 1].strip() == "///" else i
                del lines[start2:end]
                end = start2
                break
        lines[end:end] = [indent + b for b in edits[number]]
    return "\n".join(lines)


def generated(root: Path, works, funcs, src) -> dict[Path, str]:
    out = {
        root / "docs/bibliography/works.bib": bib(works),
        root / "docs/pages/bibliography.md": page(works, funcs),
    }
    by_file: dict[Path, dict[int, list[str]]] = {}
    for name, entry in funcs.items():
        if name in src and entry.get("kind"):
            path, number = src[name]
            by_file.setdefault(path, {})[number] = refs_block(name, funcs)
    for path, edits in by_file.items():
        out[path] = rewrite_rs(path.read_text(), edits)
    fpage = root / "docs/pages/functions.md"
    if fpage.exists():
        out[fpage] = sources_lines(fpage.read_text(), funcs)
    readme = root / "README.md"
    if readme.exists() and README_MARK in readme.read_text():
        total = len(src)
        done = sum(1 for n in src if is_complete(n, funcs))
        line = f"{README_MARK} Sources: {done} of {total} public functions have a complete source entry; see [the bibliography](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/bibliography.md)."
        out[readme] = re.sub(re.escape(README_MARK) + r".*", lambda _: line, readme.read_text())
    return out


def sources_lines(text: str, funcs) -> str:
    parts = re.split(r"(?m)^(?=#{2,3} )", text)
    result = []
    for chunk in parts:
        part = chunk
        m = re.match(r"### (\w+)\n", part)
        if m and m.group(1) in funcs:
            entry = funcs[m.group(1)]
            body = re.sub(r"(?m)^\*\*Sources:\*\*.*\n?", "", part).rstrip("\n")
            if entry["kind"] == "same-as":
                note = f"same method as `{entry['of']}`"
            else:
                note = (
                    "; ".join(f"`{r['work']}` ({WORDS[r['read']]})" for r in entry.get("refs", []))
                    or "definition in the method page"
                )
            method = f" Method: `{entry['method']}`." if entry.get("method") else ""
            part = f"{body}\n\n**Sources:** {note}.{method}\n\n"
        result.append(part)
    return "".join(result)


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--write", action="store_true")
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--root", default=str(Path(__file__).resolve().parent.parent))
    args = parser.parse_args(argv)
    root = Path(args.root)
    if args.write:
        works, funcs, _, _ = load(root)
        for path, text in generated(root, works, funcs, src_functions(root)).items():
            path.parent.mkdir(parents=True, exist_ok=True)
            if not path.exists() or path.read_text() != text:
                path.write_text(text)
    if args.check or not args.write:
        errors = check(root)
        for error in errors:
            print(f"bibliography: {error}", file=sys.stderr)
        return 1 if errors else 0
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
