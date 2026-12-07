"""Build hook: compile the Rust C library and place it inside the platform wheel."""

import os
import shutil
import subprocess
import sys
from pathlib import Path

from setuptools import setup
from setuptools.command.build_py import build_py
from setuptools.dist import Distribution

ROOT = Path(__file__).resolve().parent.parent
CRATE = "ricemath-elliptic-modular-capi"
LIBRARY = {
    "darwin": "libricemath_elliptic_modular_capi.dylib",
    "win32": "ricemath_elliptic_modular_capi.dll",
}.get(sys.platform, "libricemath_elliptic_modular_capi.so")


class BuildWithLibrary(build_py):
    """Run the release cargo build, then copy the shared library into ``_lib/``."""

    def run(self) -> None:
        """Build the Python files, then add the C library to the build copy."""
        super().run()
        cargo = shutil.which("cargo")
        if cargo is None:
            message = "cargo is required to build the pyrmellipticmodular wheel"
            raise RuntimeError(message)
        command = [cargo, "build", "--release", "--locked", "-p", CRATE]
        subprocess.run(command, cwd=ROOT, check=True)  # noqa: S603 - fixed argument list
        target = os.environ.get("CARGO_BUILD_TARGET")
        release = ROOT / "target" / target / "release" if target else ROOT / "target" / "release"
        destination = Path(self.build_lib) / "pyrmellipticmodular" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(release / LIBRARY, destination / LIBRARY)


class BinaryDistribution(Distribution):
    """Mark the distribution as platform specific so the wheel is never ``-any``."""

    def has_ext_modules(self) -> bool:
        """Report a native part: the bundled C library."""
        return True


setup(
    cmdclass={"build_py": BuildWithLibrary},
    distclass=BinaryDistribution,
)
