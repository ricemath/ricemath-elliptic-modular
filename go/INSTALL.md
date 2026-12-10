# Install

## Requirements

- Go 1.24 or later (the `go` line of `go.mod`).
- No C compiler.

## Add the module

```sh
go get ricemath.com/elliptic-modular@latest
```

To use a fixed version, write `@v0.1.1` in place of `@latest`.
Import the package with:

```go
import "ricemath.com/elliptic-modular"
```

## Check

```go
package main

import (
	"fmt"

	ellipticmodular "ricemath.com/elliptic-modular"
)

func main() {
	k, _ := ellipticmodular.Ellipk(0.0)
	fmt.Println(k)
}
```

The program prints `1.5707963267948966`.

## GOPROXY=direct

With `GOPROXY=direct`, use Go 1.25 or later.
The ricemath.com go-import page names the `go/` folder of the repository.
Go reads this from version 1.25.

## Offline builds

Run `go mod vendor` while you have network access.
Then build with `go build -mod=vendor ./...`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-elliptic-modular
cd ricemath-elliptic-modular/go
go test ./...
```

Some tests need the files of the repository. They run only in a clone.

## For maintainers

The folder `cgo/` holds the optional cgo package.
It needs the build tag `ricemath_capi` and the static library of the Rust C API.
