#!/usr/bin/env python3
"""Check that every built wheel contains the exact root licence files."""

from __future__ import annotations

import pathlib
import sys
import zipfile

LICENCES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")


def normalized(data: bytes) -> bytes:
    """Normalize platform line endings before comparing licence text."""
    return data.replace(b"\r\n", b"\n").replace(b"\r", b"\n")


def check(folder: pathlib.Path) -> None:
    wheels = sorted(folder.glob("*.whl"))
    if not wheels:
        raise ValueError(f"no .whl files in {folder}")
    expected = {name: normalized(pathlib.Path(name).read_bytes()) for name in LICENCES}
    for wheel in wheels:
        with zipfile.ZipFile(wheel) as archive:
            members = set(archive.namelist())
            for name, contents in expected.items():
                matches = [
                    member
                    for member in members
                    if member.endswith(f".dist-info/licenses/{name}")
                    and ".dist-info/licenses/" in member
                ]
                if not matches:
                    raise ValueError(f"{wheel.name}: missing .dist-info/licenses/{name}")
                if not any(normalized(archive.read(member)) == contents for member in matches):
                    raise ValueError(f"{wheel.name}: .dist-info/licenses/{name} differs from root {name}")


def main() -> int:
    if len(sys.argv) != 2:
        print(f"usage: {sys.argv[0]} FOLDER", file=sys.stderr)
        return 2
    try:
        check(pathlib.Path(sys.argv[1]))
    except (OSError, ValueError, zipfile.BadZipFile) as error:
        print(f"wheel licences: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
