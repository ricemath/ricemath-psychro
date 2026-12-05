Mutants missed before this row: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:38:9`, `error_code` | Delete `ErrorKind::NoConvergence` match arm | The only producer, `src/system.rs::bisect`, receives 200 iterations from both production callers on finite temperature brackets at most 540 degrees wide, which reach the width or midpoint-adjacency exit before exhausting that cap. |

This equivalence applies to the current exported API. A hypothetical
`NoConvergence` would change from kind 3 to kind 4, but no exported call can
produce it. `Error::new` is core-private, so a C API unit test cannot construct
one through a supported interface either. The core test with a deliberately
small iteration cap cannot pass that error to this private C packing helper.

The only production bisections are `System::dew_point_from_pw` and
`System::t_wet_bulb_from_hum_ratio`. Their brackets are respectively the full
validated temperature domain and the dew point through the validated dry bulb.
SI spans -100 to 200; IP spans -148 to 392. The termination width is 1e-14;
fewer than 60 exact halvings suffice, and floating-point midpoint adjacency
also terminates the loop. Probe errors return immediately. f32 wrappers use
the same f64 solvers. The iteration cap and probe callbacks are not exported.

`capi/tests/mutants_9_error_code.rs` checks both solvers through SI and IP C
exports at domain endpoints and around the triple point, including adjacent
vapour-pressure and humidity-ratio floats. It compares exact status, kind,
NUL-terminated name and output bits with the core, preserving a NaN sentinel
on error. These tests support the reachability analysis; they do not kill
the equivalent arm. Existing `mutants_1_error_code.rs` tests all documented
kind names and numeric decoding, including kind 3 with input bits. This C API
has no copied-text buffer, error-detail structure or callback export.

Validation: cargo-mutants 27.1.0 completed both requested offline sweeps;
each tested 26 mutants, caught 25 and missed only the equivalent arm above,
with no timeouts. Both new tests passed in 0.00 seconds.
`cargo test --offline --workspace -j 4`, workspace Clippy with warnings denied,
and workspace formatting checks passed. `tools/gate.sh` stops at its
prerequisite check because the `aarch64-unknown-linux-gnu` Rust target is not
installed; a full `GATE GREEN` result could not be obtained here.
