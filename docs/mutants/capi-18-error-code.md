Mutants not caught before this row: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:33:9`, `error_code` | Delete match arm `ErrorKind::NoConvergence => 3` | The only producer of `NoConvergence` is `src/system.rs::bisect` (line 348), and its two production callers (lines 418 and 640) pass `MAX_ITERATIONS = 200` on finite temperature brackets that stop by `BRACKET_WIDTH = 1e-14` or float adjacency (line 339) long before the cap, so no exported C function can receive this kind. |

This is the same mutant that rows 16 and 17 list as equivalent; the facts
above were checked again at the head of this row. `Error::new` in
`src/error.rs` (line 95) is still `pub(crate)`, so no test in the C API crate,
including a `#[cfg(test)]` module of `capi/src/lib.rs`, can build a
`NoConvergence` error to pass to the private `error_code`. The f32 modules
(`src/si32.rs`, `src/ip32.rs`) have no solver of their own. No exported
function takes an iteration cap or a solver callback.

`capi/tests/mutants_18_error_code.rs` adds supporting evidence for the
exports that reach a solver through another core function, which rows 16 and
17 did not sweep: `t_dew_point_from_hum_ratio`, `t_dew_point_from_rel_hum`,
`t_dew_point_from_t_wet_bulb`, `t_wet_bulb_from_rel_hum` and
`t_wet_bulb_from_t_dew_point`, in SI and IP units. On a grid of extreme
inputs, each C result is compared with the core result; an error gives the
core kind name and a code that names an input, and the kind is never 3. These
tests support the reachability analysis; they do not claim to kill the
equivalent mutant.
