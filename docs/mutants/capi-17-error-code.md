Mutants not caught before this row: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:33:9`, `error_code` | Delete match arm `ErrorKind::NoConvergence => 3` | The only producer of `NoConvergence` is `src/system.rs::bisect` (line 348), and its two production callers (lines 418 and 640) pass `MAX_ITERATIONS = 200` on finite temperature brackets that stop by `BRACKET_WIDTH = 1e-14` or float adjacency (line 339) long before the cap, so no exported C function can receive this kind. |

The equivalence holds for the current exported C API. Without the arm, a
`NoConvergence` error would encode as kind 4 instead of kind 3, but no C
caller can cause that error. `Error::new` in `src/error.rs` (line 95) is
`pub(crate)`, so a test in the C API crate, including a `#[cfg(test)]` module
of `capi/src/lib.rs`, cannot build such an error to pass to the private
`error_code`. No exported function takes an iteration cap or a solver callback.

`capi/tests/mutants_17_error_code.rs` adds supporting evidence for the f32
exports (`*_si_f32` and `*_ip_f32` dew-point and wet-bulb solvers), which row
16 did not cover: on a grid of extreme f32 inputs, each result is compared
with the core `si32` or `ip32` result, an error gives the core kind name and a
code that names an input, and the kind is never 3. It also checks that code 3
with any input position decodes to kind 3 and the name `no_convergence`.
These tests support the reachability analysis; they do not claim to kill the
equivalent mutant.
