Mutants not caught before this row: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:33:9`, `error_code` | Delete match arm `ErrorKind::NoConvergence => 3` | The only producer of `NoConvergence` is `src/system.rs::bisect` (line 348), and its two production callers (lines 418 and 640) pass `MAX_ITERATIONS = 200` on finite temperature brackets at most 540 degrees wide, which stop by `BRACKET_WIDTH = 1e-14` or float adjacency (line 339) after about 56 halvings, so no exported C function can receive this kind. |

The equivalence holds for the current exported C API. Without the arm, a
`NoConvergence` error would encode as kind 4 instead of kind 3, but no C
caller can cause that error. `Error::new` in `src/error.rs` is `pub(crate)`,
so a test in the C API crate, including a `#[cfg(test)]` module of
`capi/src/lib.rs`, cannot build such an error to pass to the private
`error_code`. No exported function takes an iteration cap or a solver
callback, and the f32 wrappers use the same f64 solvers.

`capi/tests/mutants_16_error_code.rs` calls the SI and IP dew-point and
wet-bulb solver exports on a grid of extreme inputs (NaN, infinities, the
largest float, the smallest normal float, signed zeros, 1e300) and compares
each result with the core: success gives code 0 and the core output bits; an
error gives the core kind name through `rm_psychro_error_kind_name`, a code
that names an input, and never kind 3. These tests support the reachability
analysis; they do not claim to kill the equivalent mutant.
