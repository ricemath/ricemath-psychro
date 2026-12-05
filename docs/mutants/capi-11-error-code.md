Mutants missed before this row: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:38:9`, `error_code` | Delete match arm `ErrorKind::NoConvergence => 3` | The sole producer is `src/system.rs::bisect`, whose two production callers supply 200 iterations on finite temperature brackets no wider than 540 degrees, so width or midpoint-adjacency termination occurs before that error can reach the C encoder. |

This equivalence concerns the current exported API. A hypothetical error of
this kind would change from code kind 3 to kind 4, but `Error::new` is private
to the core crate. Neither an exported C caller nor a C API unit test can
construct that error through a supported interface. The core's small-cap
bisection test has access that the C API does not expose.

The production callers are `System::dew_point_from_pw` (bracket
`[t_min, t_max]`) and `System::t_wet_bulb_from_hum_ratio` (bracket
`[dew, t_dry_bulb]`). Validated bounds are -100 to 200 in SI and -148 to 392
in IP. Bisection stops at width `1e-14` or when the midpoint reaches an end;
fewer than 60 exact halvings suffice even for the wider IP bracket.
Floating-point adjacency also terminates the solver. Probe errors propagate
immediately. The f32 wrappers use the same f64 solvers, and neither the
iteration cap nor the probe callback is exported.

`capi/tests/mutants_11_error_code.rs` checks signed input bits and the exact
kind and NUL-terminated name for every documented kind, including kind 3.
Its SI and IP solver scenarios compare C codes and output bits against the
core at temperature endpoints and near zero, including adjacent pressures
outside the endpoints and preservation of output bits on error. These tests
support the reachability analysis; they do not kill the equivalent mutant.
There is no copied-text buffer, error-detail structure or callback in this C API.

Validation: both requested offline sweeps with cargo-mutants 27.1.0 tested
26 mutants, caught 25 and missed only the equivalent arm above, with no
timeouts. All three new tests passed in 0.00 seconds; the offline workspace
tests, workspace formatting check and C API Clippy with warnings denied
passed. `tools/gate.sh` stops at its prerequisite check because the Rust
target `aarch64-unknown-linux-gnu` is not installed, so `GATE GREEN` could
not be verified in this environment.
