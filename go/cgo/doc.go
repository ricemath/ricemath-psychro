// Package psychrocgo calls the Rust psychrometric code through its C library.
//
// It is optional. It needs cgo, a C compiler and the static library
// target/release/libricemath_psychro_capi.a (`cargo build --release -p
// ricemath-psychro-capi`). The pure Go package psychro is the default choice; its
// results have the same bits as the Rust results, and the tests here prove it.
//
// This package is for tests in a clone of the repository. Build the C library first
// (`cargo build --release` of the capi crate, as tools/gate.sh does). Then run
// `go test -tags ricemath_capi ./cgo/...` in go/. It does not work from the module cache.
package psychrocgo
