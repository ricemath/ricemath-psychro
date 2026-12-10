# Contributing

The Go code is a port. The behaviour comes from the Rust crate and from `spec/` in this repository. A change starts there. Then the Go code follows.

## Test

- In `go/`, run `go test ./...`.
- In the repository root, run `tools/gate.sh` for everything.

## Format and lint

`tools/gate.sh` runs gofumpt, goimports, staticcheck and golangci-lint. The rules of golangci-lint are in [.golangci.yml](.golangci.yml). Write a lint exception only as `//nolint:<linter> // reason`.

## Fixtures

The files in `go/testdata/fixtures` are copies of `tests/fixtures`. The gate checks this. Do not edit them by hand.

## Problems

Report problems at https://github.com/ricemath/ricemath-psychro/issues.
