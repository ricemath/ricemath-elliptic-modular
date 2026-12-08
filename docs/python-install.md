# Install pyrmathellipticmodular

## Requirements

The package needs CPython 3.11 or later (`requires-python = ">=3.11"`).
Each wheel has the tag `cp311-abi3`, so one wheel serves all these versions.
The package has no runtime dependency.
The [wheel notes](python-wheels.md) list the platforms.

## Make a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
. .venv/bin/activate
```

On Windows (PowerShell):

```powershell
python -m venv .venv
.venv\Scripts\Activate.ps1
```

## Install the package

```sh
pip install pyrmathellipticmodular
```

## Check the installation

Run this command:

```sh
python -c "import pyrmathellipticmodular as em; print(em.ellipk(0.5))"
```

The command prints `1.8540746773013717`. The same check as Python code:

```python
import pyrmathellipticmodular as em

print(em.ellipk(0.5))
```

## Build from source

Do these steps when no wheel matches your platform.

1. Install CPython 3.11 or later.
2. Install Rust with the `stable` channel, as `rust-toolchain.toml` selects. The minimum Rust version is 1.85.
3. Install maturin with `pip install "maturin>=1.8,<2"`.
4. Get the source with `git clone https://github.com/ricemath/ricemath-elliptic-modular`.
5. Go to the `python/` folder of the source.
6. Build the wheel with the command below.
7. Install the wheel file from `../target/wheels/` with `pip install`.

```sh
maturin build --release --offline --locked --interpreter python3 --out ../target/wheels
```

The `--offline` option needs the Rust dependencies on your disk.
If they are not there, remove `--offline` from the command.
On Windows, give `--interpreter python` if you have no `python3` command.

## Use a C library that you built

A wheel holds the compiled module and does not need the C library.
The package uses its ctypes layer only when it cannot import the compiled module.
An example is a source checkout with `python/` on `PYTHONPATH`.
The ctypes layer loads the C library of this repository.

Build the C library in the root folder of the source:

```sh
cargo build --locked --release -p ricemath-elliptic-modular-capi
```

The result is in `target/release/`:

- Linux: `libricemath_elliptic_modular_capi.so`
- macOS: `libricemath_elliptic_modular_capi.dylib`
- Windows: `ricemath_elliptic_modular_capi.dll`

To select the library, set `RICEMATH_ELLIPTIC_MODULAR_LIB` to its path before the import.
For example, on Linux:

```sh
export RICEMATH_ELLIPTIC_MODULAR_LIB="$PWD/target/release/libricemath_elliptic_modular_capi.so"
```

Without this variable, the ctypes layer looks in `_lib/` beside `_native.py`.
Then it looks in `target/release/` of the checkout.

## Error when no library is found

The import raises `LibraryNotFoundError`, which is a subclass of `OSError`.
The message has this form:

```text
Cannot load RICEMATH_ELLIPTIC_MODULAR_LIB=None; installed wheel library: <path>; repository default: <path>
```

If you set the variable, the message shows your path in place of `None`.

## Uninstall

```sh
pip uninstall pyrmathellipticmodular
```
