// Package psychrocgo calls the Rust psychrometric code through its C library.
//
// It is optional. It needs cgo, a C compiler and the static library
// target/release/libricemath_psychro_capi.a (`cargo build --release -p
// ricemath-psychro-capi`). The pure Go package psychro is the default choice; its
// results have the same bits as the Rust results, and the tests here prove it.
package psychrocgo
