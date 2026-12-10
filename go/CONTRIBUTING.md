# Contributing

The Go code is a port.
The behaviour comes from the Rust crate and from `spec/` in this repository.
A change starts there, then the Go code follows.

## Test

Run `go test ./...` in `go/`.
Run `tools/gate.sh` in the repository root to check everything.
The last line of a good run is `GATE GREEN`.

## Format and lint

The gate runs `gofumpt`, `goimports`, `go vet`, `staticcheck` and `golangci-lint`.
The settings of `golangci-lint` are in [.golangci.yml](.golangci.yml).
The library uses the standard library only.
Do not add a `require` line or a `go.sum` file.

## Fixtures

The files in `testdata/fixtures` are copies of `tests/fixtures` in the repository root.
The gate checks this.
Do not edit them by hand.

## Problems

Report problems at https://github.com/ricemath/ricemath-elliptic-modular/issues.
