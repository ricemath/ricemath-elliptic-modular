"""Gate check of spec/*.yaml (standard library only): python3 -I tools/check_specs.py.

Each spec names a function module declared in src/lib.rs, has the keys below, a `read:` value
for each citation, the routes O and P (and X where scipy has the function) each with a test
file, and a fixture `<file> <key>` whose key has rows in that file (or `all`). Each `pub fn`
of a function module is in the `functions` list of exactly one spec of that module. A spec
has status `implemented` exactly when all its
functions exist (a part is an error), and then its test file exists.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
MODULES = [
    "batch",
    "complete",
    "modular_group",
    "nome",
    "jacobi",
    "jacobi_complex",
    "theta",
    "modular",
    "eta",
    "curve",
]
KEYS = [
    "name",
    "module",
    "status",
    "row",
    "functions",
    "signatures",
    "summary",
    "fixture",
    "formula",
    "range_note",
    "citations",
    "validation",
    "types",
]
READ = {"direct", "via", "none"}


def implemented_functions(errors: list[str]) -> dict[str, str]:
    """Collect public functions from the declared function modules."""
    lib = (ROOT / "src" / "lib.rs").read_text(encoding="utf-8")
    fns = {}
    for mod in MODULES:
        path = ROOT / "src" / f"{mod}.rs"
        files = [path]
        if not path.is_file() and (ROOT / "src" / mod).is_dir():
            files = sorted((ROOT / "src" / mod).glob("*.rs"))
        if not all(f.is_file() for f in files) or f"pub mod {mod};" not in lib:
            errors.append(f"module {mod}: src/{mod}.rs missing or not declared in src/lib.rs")
            continue
        for f in files:
            for name in re.findall(r"^pub fn (\w+)", f.read_text(encoding="utf-8"), re.MULTILINE):
                fns[name] = mod
    return fns


def check_fixture(fixture: str, where: pathlib.Path, errors: list[str]) -> None:
    """Check that the named fixture and key exist."""
    parts = fixture.split()
    if len(parts) != 2:
        errors.append(f"{where}: fixture must be '<file> <key>'")
        return
    path = ROOT / "tests" / ("" if parts[0].startswith("data/") else "fixtures") / parts[0]
    if not path.is_file():
        errors.append(f"{where}: fixture file {parts[0]} missing")
        return
    ks = {
        line.split("\t", 1)[0]
        for line in path.read_text(encoding="utf-8").splitlines()
        if not line.startswith("#")
    }
    if parts[1] != "all" and parts[1] not in ks:
        errors.append(f"{where}: fixture key {parts[1]} has no rows in {parts[0]}")


def listed_functions(top: dict[str, str]) -> list[str]:
    """Return the function names in a spec's inline list."""
    return [f.strip() for f in top["functions"].strip("[]").split(",") if f.strip()]


def check_validation(
    text: str,
    top: dict[str, str],
    fns: dict[str, str],
    where: pathlib.Path,
    errors: list[str],
) -> None:
    """Check citations, validation routes, and implementation status."""
    mod, status = top["module"], top["status"]
    listed = listed_functions(top)
    reads = re.findall(r"^\s+read:\s*(\S+)", text, re.MULTILINE)
    if not reads or any(r not in READ for r in reads):
        errors.append(f"{where}: each citation needs read: direct, via or none")
    if len(re.findall(r"^\s+read:\s*via\b", text, re.MULTILINE)) != len(
        re.findall(r"^\s+via:", text, re.MULTILINE)
    ):
        errors.append(f"{where}: each citation with read: via needs a via: line")
    routes = re.findall(r"^\s+- route:\s*(\S+)", text, re.MULTILINE)
    tests = re.findall(r"^\s+test:\s*(\S+)", text, re.MULTILINE)
    if sorted(routes) not in (["O", "P"], ["O", "P", "X"]) or len(tests) != len(routes):
        errors.append(f"{where}: needs the routes O and P (and X or not), each with a test")
    exist = [fns.get(f) == mod for f in listed]
    if status not in ("planned", "implemented"):
        errors.append(f"{where}: status must be planned or implemented")
    elif any(exist) and not all(exist):
        errors.append(f"{where}: only some of {listed} exist in src/{mod}.rs")
    elif all(exist) != (status == "implemented"):
        errors.append(
            f"{where}: status {status}, but the functions in src/{mod}.rs exist: {all(exist)}"
        )
    elif status == "implemented":
        errors += [
            f"{where}: test file {t} missing" for t in set(tests) if not (ROOT / t).is_file()
        ]


def check_functions(
    listed: list[str],
    text: str,
    where: pathlib.Path,
    owner: dict[str, pathlib.Path],
    errors: list[str],
) -> None:
    """Record function ownership and check that signatures name each function."""
    for f in listed:
        if f in owner:
            errors.append(f"{where}: {f} is also in {owner[f]}")
        owner[f] = where
        if f"pub fn {f}<" not in text and f"pub fn {f}(" not in text:
            errors.append(f"{where}: signatures do not name pub fn {f}")


def main() -> None:
    """Check all specs and report inconsistencies."""
    errors = []
    fns = implemented_functions(errors)
    owner = {}
    specs = sorted((ROOT / "spec").glob("*.yaml"))
    for spec in specs:
        text = spec.read_text(encoding="utf-8")
        top = dict(re.findall(r"^(\w+):\s*(.*)$", text, re.MULTILINE))
        where = spec.relative_to(ROOT)
        missing = [k for k in KEYS if k not in top]
        if missing:
            errors.append(f"{where}: missing keys {missing}")
            continue
        name, mod = top["name"], top["module"]
        if spec.stem != name:
            errors.append(f"{where}: file name differs from name {name}")
        if mod not in MODULES:
            errors.append(f"{where}: module {mod} is not a function module")
        listed = listed_functions(top)
        if not listed:
            errors.append(f"{where}: functions list is empty")
        check_functions(listed, text, where, owner, errors)
        check_fixture(top["fixture"], where, errors)
        check_validation(text, top, fns, where, errors)
    errors += [
        f"src/{mod}.rs: pub fn {n} is in no spec" for n, mod in fns.items() if n not in owner
    ]
    for e in errors:
        print(f"check_specs: {e}", file=sys.stderr)
    if errors:
        sys.exit(1)
    print(
        f"check_specs: {len(specs)} specs, {len(owner)} functions, "
        f"{len(fns)} implemented, all consistent"
    )


if __name__ == "__main__":
    main()
