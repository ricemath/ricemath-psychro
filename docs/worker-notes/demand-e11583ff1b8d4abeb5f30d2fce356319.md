# PSYCHRO-MUTANTS-2-AARCH64 worker notes

Plan: the 38 missed mutants are all at lines 107-151 of src/simd/aarch64.rs, inside its
`#[cfg(all(test, feature = "std"))] mod tests` (SPECIAL table, `columns`, `compare`).
The module is compiled only for `aarch64` with NEON (src/simd/mod.rs:9), and this host is x86_64.
So no test built here can see them. I will run cargo-mutants to confirm, then list each one as
equivalent in docs/mutants/2-aarch64.md with the code fact, and keep src/ unchanged.

- Started cargo mutants run in background; read src/simd/mod.rs (cfg gate at line 9).
