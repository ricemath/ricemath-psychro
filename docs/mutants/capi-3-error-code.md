Mutants missed before this row: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:38:9`, `error_code` | Delete `ErrorKind::NoConvergence` match arm | The only core producer is `src/system.rs::bisect`, whose two production callers use 200 iterations on finite temperature brackets of width at most 540 and stop at width `1.0e-14` or midpoint adjacency, so no exported call can reach exhaustion. |

This is equivalence for the current exported API, not for arbitrary errors.
`Error::new` is private to the core crate (`src/error.rs`); the C API cannot
construct this error through a supported interface, even in its unit tests.
The core's small-iteration-cap test can exhaust the solver, but cannot pass
that error to the C API. No production change is needed.

The two calls are in `System::dew_point_from_pw` and
`System::t_wet_bulb_from_hum_ratio`. The first brackets the full temperature
domain; the second brackets the dew point and the validated dry bulb. SI
bounds are -100 to 200, and IP bounds are -148 to 392. Each successful probe
halves the bracket, while a probe error returns immediately. Fewer than 60
exact halvings suffice to meet the width threshold; floating-point rounding
can instead terminate at midpoint adjacency. Neither the iteration cap nor
the probe callback is exposed to a C caller. The f32 core wrappers widen
inputs and use these same f64 solvers.

`capi/tests/mutants_3_error_code.rs` checks the SI and IP f32 solver brackets
against core results, including exact return codes, decoded kinds, static
kind names and output bits. Rounded f32 saturation pressures at domain
endpoints can be outside the inverse solver range; those cases must return
the core out-of-range error and preserve the output sentinel. These checks
complement the previous row's f64 boundary tests; they do not claim to kill the equivalent arm. The existing
`mutants_1_error_code.rs` tests every kind's exact numeric decoder and static
name, including kind 3 with input bits. This C API has no text-copy buffer,
error-detail structure or callback export to exercise.

Validation with cargo-mutants 27.1.0: both requested offline sweeps tested
26 mutants, caught 25, and missed only the equivalent arm above, with no
timeouts or build failures. Both new tests passed in 0.00 seconds. C API
Clippy with warnings denied and workspace formatting checks passed.
The full gate could not run beyond prerequisites: the required
`thumbv7em-none-eabihf` Rust target is not installed.
`cargo test --offline --workspace -j 4` also passed, including the two new tests.
