# Install qinfo

## Requirements

- Go 1.24 or later (the `go` line of go.mod).
- No C compiler.

## Install

```sh
go get ricemath.com/qinfo@latest
```

Use a fixed version with `go get ricemath.com/qinfo@v0.1.1`.

Import the package:

```go
import "ricemath.com/qinfo"
```

## Check

```go
package main

import (
	"fmt"

	"ricemath.com/qinfo"
)

func main() { fmt.Println(qinfo.Version) }
```

## GOPROXY=direct

With `GOPROXY=direct`, use Go 1.25 or later.
The ricemath.com go-import page names the go/ folder of the repository. Go reads this from version 1.25.

## Offline builds

Run `go mod vendor` while you have network access.
Then build with `go build -mod=vendor ./...`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-qinfo
cd ricemath-qinfo/go
go test ./...
```

Some tests read files of the repository. They run only in a clone.

## For maintainers

The optional package `ricemath.com/qinfo/cgo` calls the Rust C library through cgo.
Its files carry the build tag `ricemath_capi`.
Build the C library first. Then run `go test -tags ricemath_capi ./cgo/...` in this folder.
