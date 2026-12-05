Mutants missed before this row: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:38:9`, `error_code` | Delete match arm `ErrorKind::NoConvergence => 3` | The only producer is `src/system.rs::bisect`, whose two production callers supply 200 iterations on finite temperature brackets no wider than 540 degrees, so width or midpoint-adjacency termination occurs before the cap can produce this error. |

This equivalence concerns the current exported C API. Deleting the arm would
encode a hypothetical `NoConvergence` as kind 4 rather than kind 3, but the
current API cannot produce that error. `Error::new` is private to the core
crate, so neither an integration test nor a C API unit test can manufacture
one through a supported constructor.

The production calls to `bisect` are in `System::dew_point_from_pw` and
`System::t_wet_bulb_from_hum_ratio`. The former uses the full temperature
range; the latter uses the dew point through the validated dry bulb. SI
bounds are -100 to 200, and IP bounds are -148 to 392. Each call supplies
`MAX_ITERATIONS = 200`. The stop width is `BRACKET_WIDTH = 1e-14`;
56 exact halvings of the largest bracket suffice, and floating-point
midpoint adjacency provides another successful termination condition.
Probe errors propagate immediately and do not create `NoConvergence`.
The f32 wrappers widen inputs and use these same f64 solvers.

`capi/tests/mutants_14_error_code.rs` supports this analysis by checking both
solver exports at both domain endpoints, for SI/IP and f64/f32, against the
core result codes and bits, including boundary rounding errors. It also checks
exact code 769 for zero pressure on the third input and unchanged output bits, and decodes every documented kind
with input bits through the exported helpers, including the exact trailing
NUL. These tests do not claim to kill the equivalent mutation. There is no
exported iteration limit, callback, copied-text buffer or error-detail struct
in this API.

Validation: both offline cargo-mutants 27.1.0 sweeps tested 26 mutants,
caught 25 and missed only the equivalent arm above, with no timeouts.
The five new tests passed in 0.00 seconds. `cargo test --offline --workspace
-j 4`, workspace Clippy with warnings denied, and `cargo fmt --all --check`
passed. Both attempts to run `tools/gate.sh` exited 1 at the prerequisite
check because the Rust target `aarch64-unknown-linux-gnu` is not installed;
the full gate could not run in this environment.
