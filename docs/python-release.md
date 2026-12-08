# Releasing the Python package pyrmathellipticmodular

The package is published to PyPI by `.github/workflows/wheels.yml` on a `py-v*` tag. The upload uses
PyPI trusted publishing: no token and no secret is stored in the repository.

## One-time setup

The PyPI trusted publisher must exist before the first tag. Add it on PyPI with these fields:

- PyPI project: `pyrmathellipticmodular`
- Owner: `ricemath`
- Repository: `ricemath-elliptic-modular`
- Workflow: `wheels.yml`
- Environment: `pypi`

## Release steps

1. Bump `version` in `python/pyproject.toml`.
2. Merge the change to the main branch.
3. Push the tag `py-v<version>` on the main branch, for example `py-v0.1.0` for version `0.1.0`.

The `publish` job runs only after all wheel builds pass. It stops when the version in
`python/pyproject.toml` differs from the tag, or when a file in `dist` does not start with
`pyrmathellipticmodular-`.

A tag `v*` starts the Rust crate workflows only, not this one.
