#!/usr/bin/env python3
"""Check the vendored copy of ricemath-core against its SNAPSHOT file.

Usage: check_core_snapshot.py [folder]      (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test   (works on copies below target/)

Each `file <sha256> <path>` line of SNAPSHOT must match one regular file. A missing, extra,
changed or linked file is an error that names the file. Standard library only.
"""
import hashlib
import os
import shutil
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DEFAULT = os.path.join(ROOT, "vendor", "generated", "num-core")


def check(folder):
    """Return a list of error strings for the folder."""
    errors = []
    snap = os.path.join(folder, "SNAPSHOT")
    if os.path.islink(snap) or not os.path.isfile(snap):
        return [f"SNAPSHOT: missing or not a regular file in {folder}"]
    expected = {}
    with open(snap, encoding="utf-8") as fh:
        for line in fh:
            parts = line.rstrip("\n").split(" ", 2)
            if parts[0] == "file" and len(parts) == 3:
                expected[parts[2]] = parts[1]
    if not expected:
        errors.append("SNAPSHOT: no file lines")
    found = set()
    for base, dirs, files in os.walk(folder, followlinks=False):
        for name in dirs + files:
            full = os.path.join(base, name)
            rel = os.path.relpath(full, folder).replace(os.sep, "/")
            if os.path.islink(full):
                errors.append(f"{rel}: is a link")
            elif os.path.isfile(full) and rel != "SNAPSHOT":
                found.add(rel)
    for rel, digest in sorted(expected.items()):
        full = os.path.join(folder, rel)
        if rel not in found:
            if not os.path.islink(full):
                errors.append(f"{rel}: missing")
            continue
        with open(full, "rb") as fh:
            if hashlib.sha256(fh.read()).hexdigest() != digest:
                errors.append(f"{rel}: changed")
    for rel in sorted(found - set(expected)):
        errors.append(f"{rel}: extra file")
    return errors


def self_test():
    """Run the checker on copies below target/ with each kind of fault."""
    work = os.path.join(ROOT, "target", "check_core_snapshot_selftest")
    shutil.rmtree(work, ignore_errors=True)
    os.makedirs(work)
    try:
        def fresh(name):
            dest = os.path.join(work, name)
            shutil.copytree(DEFAULT, dest, symlinks=True)
            return dest

        good = fresh("good")
        assert check(good) == [], check(good)
        changed = fresh("changed")
        with open(os.path.join(changed, "src", "measured.rs"), "ab") as fh:
            fh.write(b" ")
        assert check(changed) == ["src/measured.rs: changed"], check(changed)
        missing = fresh("missing")
        os.remove(os.path.join(missing, "src", "rules.rs"))
        assert check(missing) == ["src/rules.rs: missing"], check(missing)
        extra = fresh("extra")
        with open(os.path.join(extra, "src", "extra.rs"), "w", encoding="utf-8") as fh:
            fh.write("\n")
        assert check(extra) == ["src/extra.rs: extra file"], check(extra)
        linked = fresh("linked")
        target = os.path.join(linked, "src", "rules.rs")
        os.remove(target)
        os.symlink("lib.rs", target)
        assert check(linked) == ["src/rules.rs: is a link"], check(linked)
    finally:
        shutil.rmtree(work, ignore_errors=True)
    print("check_core_snapshot: self-test ok")
    return 0


def main(argv):
    if argv[1:] == ["--self-test"]:
        return self_test()
    folder = argv[1] if len(argv) > 1 else DEFAULT
    errors = check(folder)
    for e in errors:
        print(f"check_core_snapshot: {e}", file=sys.stderr)
    if not errors:
        print("check_core_snapshot: ok")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
