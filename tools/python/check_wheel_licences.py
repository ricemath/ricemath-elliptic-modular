#!/usr/bin/env python3
"""Check that every built wheel contains the exact root licence files."""

from __future__ import annotations

import pathlib
import sys
import zipfile

LICENCES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")


class WheelLicenceError(Exception):
    """Report missing or changed wheel licence content."""

    def __init__(self, subject: str, problem: str) -> None:
        """Create a concise wheel validation error."""
        super().__init__(f"{subject}: {problem}")


def normalized(data: bytes) -> bytes:
    """Normalize platform line endings before comparing licence text."""
    return data.replace(b"\r\n", b"\n").replace(b"\r", b"\n")


def check(folder: pathlib.Path) -> None:
    """Validate licence files in every wheel under folder."""
    wheels = sorted(folder.glob("*.whl"))
    if not wheels:
        raise WheelLicenceError(str(folder), "no .whl files")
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
                    problem = f"missing .dist-info/licenses/{name}"
                    raise WheelLicenceError(wheel.name, problem)
                if any(normalized(archive.read(member)) != contents for member in matches):
                    problem = f".dist-info/licenses/{name} differs from root {name}"
                    raise WheelLicenceError(wheel.name, problem)


def main() -> int:
    """Check command line input and return process status."""
    if len(sys.argv) != 2:
        print(f"usage: {sys.argv[0]} FOLDER", file=sys.stderr)
        return 2
    try:
        check(pathlib.Path(sys.argv[1]))
    except (OSError, WheelLicenceError, zipfile.BadZipFile) as error:
        print(f"wheel licences: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
