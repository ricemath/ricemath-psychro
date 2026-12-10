Mutants not caught before this row: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:33:9`, `error_code` | Delete match arm `ErrorKind::NoConvergence => 3` | The only production code that builds `NoConvergence` is `bisect` in `src/system.rs`, whose two production callers pass a cap of 200 halvings on range-checked temperature brackets that end earlier by `BRACKET_WIDTH` or float adjacency, so no exported C function can pass this kind to `error_code`. |

`Error::new` is `pub(crate)` in `src/error.rs`, so a test in the C library
package, including a `#[cfg(test)]` module, cannot build this error either.
For this reason the row adds no test file.

Method: the match arm was deleted by hand, `cargo test --offline -p
ricemath-psychro-capi` passed with the changed code, and the arm was restored.
The `cargo mutants` command was not permitted in the session that wrote this
file, so this file records no `cargo mutants` result.
