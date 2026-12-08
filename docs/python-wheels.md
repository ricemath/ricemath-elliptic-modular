# pyrmathellipticmodular wheels

## Platforms

The workflow [`wheels.yml`](../.github/workflows/wheels.yml) builds these wheels.
In the tags, `<version>` is the glibc version that the build tool selects.

| Operating system | CPU | Platform tag | Python and ABI tag | Tested in the workflow |
|---|---|---|---|---|
| Linux (glibc) | x86_64 | `manylinux_<version>_x86_64` | `cp311-abi3` | yes |
| Linux (musl) | x86_64 | `musllinux_1_2_x86_64` | `cp311-abi3` | no |
| Linux (glibc) | aarch64 | `manylinux_<version>_aarch64` | `cp311-abi3` | yes |
| Linux (musl) | aarch64 | `musllinux_1_2_aarch64` | `cp311-abi3` | no |
| macOS | x86_64 | `macosx_11_0_x86_64` | `cp311-abi3` | yes |
| macOS | arm64 | `macosx_11_0_arm64` | `cp311-abi3` | yes |
| Windows | amd64 | `win_amd64` | `cp311-abi3` | yes |

## Minimum system versions

- macOS: 11.0. The workflow sets `MACOSX_DEPLOYMENT_TARGET`.
- musl Linux: musl 1.2, from the `musllinux_1_2` setting.
- glibc Linux: the workflow sets no fixed version (`manylinux: auto`). Read the tag in the wheel file name.

## Contents of a wheel

- The compiled pyo3 module `pyrmathellipticmodular._native_pyo3`, which holds the Rust core.
- The Python files of the package, which include the ctypes layer (`_native.py`, `_functions.py`, `_errors.py`).
- The type marker `py.typed` and the stub files `__init__.pyi` and `_native_pyo3.pyi`.

A wheel does not hold the C library.
The ctypes layer needs that library, but the compiled module does not.

## Runtime dependencies

There are none (`dependencies = []`).

## Source distribution

The workflow builds wheels only. It builds no source distribution.
To build on a different platform, see [Build from source](python-install.md#build-from-source).

## How the wheels are made

The workflow starts when a tag `v*` is pushed, or when a person starts it by hand.
It uses `maturin-action` with the options `--release --locked`.
It keeps each wheel as a workflow artifact.
The workflow has no step that uploads to PyPI.
