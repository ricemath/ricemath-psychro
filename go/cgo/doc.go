// Package psychrocgo calls the Rust psychrometric code itself through its C library.
//
// It is an optional package. It needs cgo, a C compiler and the static library
// target/release/libricemath_psychro_capi.a, which `cargo build --release -p
// ricemath-psychro-capi` makes. Without cgo the package has no code, so builds with
// CGO_ENABLED=0 still pass.
//
// The pure Go package psychro is the default choice. It needs no C compiler and no
// Rust build, and its results have the same bits as the Rust results. The tests of
// this package prove that on every fixture row.
package psychrocgo
