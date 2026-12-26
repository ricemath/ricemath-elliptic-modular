"""Check the vendored copy of ricemath-core against its SNAPSHOT file.

Usage: check_core_snapshot.py [folder]      (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test   (works on copies below target/)

Each `file <sha256> <path>` line of SNAPSHOT must match one regular file. A missing, extra,
changed or linked file is an error that names the file. Standard library only.
"""

import hashlib
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "vendor" / "generated" / "num-core"


def read_snapshot(snap: Path) -> dict[str, str]:
    """Return the path to digest map of the `file` lines."""
    expected: dict[str, str] = {}
    for line in snap.read_text(encoding="utf-8").splitlines():
        parts = line.split(" ", 2)
        if parts[0] == "file" and len(parts) == 3:
            expected[parts[2]] = parts[1]
    return expected


def check(folder: Path) -> list[str]:
    """Return a list of error strings for the folder."""
    snap = folder / "SNAPSHOT"
    if snap.is_symlink() or not snap.is_file():
        return [f"SNAPSHOT: missing or not a regular file in {folder}"]
    expected = read_snapshot(snap)
    errors = [] if expected else ["SNAPSHOT: no file lines"]
    found = set()
    for full in sorted(folder.rglob("*")):
        rel = full.relative_to(folder).as_posix()
        if full.is_symlink():
            errors.append(f"{rel}: is a link")
        elif full.is_file() and rel != "SNAPSHOT":
            found.add(rel)
    for rel, digest in sorted(expected.items()):
        full = folder / rel
        if rel in found:
            if hashlib.sha256(full.read_bytes()).hexdigest() != digest:
                errors.append(f"{rel}: changed")
        elif not full.is_symlink():
            errors.append(f"{rel}: missing")
    errors.extend(f"{rel}: extra file" for rel in sorted(found - set(expected)))
    return errors


def fresh(work: Path, name: str) -> Path:
    """Copy the checked folder to a new place below the work folder."""
    dest = work / name
    shutil.copytree(DEFAULT, dest, symlinks=True)
    return dest


def self_test() -> int:
    """Run the checker on copies below target/ with each kind of fault."""
    work = ROOT / "target" / "check_core_snapshot_selftest"
    shutil.rmtree(work, ignore_errors=True)
    work.mkdir(parents=True)
    try:
        good = fresh(work, "good")
        assert check(good) == [], check(good)
        changed = fresh(work, "changed")
        with (changed / "src" / "measured.rs").open("ab") as fh:
            fh.write(b" ")
        assert check(changed) == ["src/measured.rs: changed"], check(changed)
        missing = fresh(work, "missing")
        (missing / "src" / "rules.rs").unlink()
        assert check(missing) == ["src/rules.rs: missing"], check(missing)
        extra = fresh(work, "extra")
        (extra / "src" / "extra.rs").write_text("\n", encoding="utf-8")
        assert check(extra) == ["src/extra.rs: extra file"], check(extra)
        linked = fresh(work, "linked")
        target = linked / "src" / "rules.rs"
        target.unlink()
        target.symlink_to("lib.rs")
        assert check(linked) == ["src/rules.rs: is a link"], check(linked)
    finally:
        shutil.rmtree(work, ignore_errors=True)
    sys.stdout.write("check_core_snapshot: self-test ok\n")
    return 0


def main(argv: list[str]) -> int:
    """Run the check on the folder of the argument, or the self-test."""
    if argv[1:] == ["--self-test"]:
        return self_test()
    folder = Path(argv[1]) if len(argv) > 1 else DEFAULT
    errors = check(folder)
    for e in errors:
        sys.stderr.write(f"check_core_snapshot: {e}\n")
    if not errors:
        sys.stdout.write("check_core_snapshot: ok\n")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
