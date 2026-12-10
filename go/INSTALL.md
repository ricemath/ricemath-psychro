# Install

## Requirements

- Go 1.24 or newer (the `go` line of `go.mod`).
- No C compiler.

## Add the module

```sh
go get ricemath.com/psychro@latest
```

To fix a version, use `@v0.1.0`.

```sh
go get ricemath.com/psychro@v0.1.0
```

Import the package:

```go
import "ricemath.com/psychro"
```

## Check the install

```go
package main

import (
	"fmt"

	"ricemath.com/psychro"
)

func main() {
	dew, _ := psychro.SI.TDewPointFromRelHum(25, 0.5)
	fmt.Printf("%.4f\n", dew)
}
```

The program prints `13.8640`.

## GOPROXY=direct

With `GOPROXY=direct`, use Go 1.25 or newer. The go-import page of ricemath.com names the `go/` folder of the repository. Go reads that form from version 1.25.

## Offline builds

Run `go mod vendor` while you have network access. Then build with `go build -mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-psychro
cd ricemath-psychro/go
go test ./...
```

Some tests read files of the repository outside `go/`. They run only in a clone.

## For maintainers

The package `ricemath.com/psychro/cgo` calls the Rust C library. It needs cgo and a C compiler. Its tests use the build tag `ricemath_capi`. Build the static library of `capi/` first, then run `go test -tags ricemath_capi ./cgo/...`.
