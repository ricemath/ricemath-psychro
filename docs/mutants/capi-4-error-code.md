Mutants missed before this row: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:38:9`, `error_code` | Delete `ErrorKind::NoConvergence` match arm | The only core producer is `src/system.rs::bisect`, and its two production callers use bounded temperature brackets, a width or midpoint-adjacency stop, and 200 iterations, so neither can exhaust the cap and supply this kind to the C API. |

This equivalence applies to the current exported API. Deleting the arm would
encode a hypothetical `NoConvergence` error as kind 4 instead of kind 3, but
`Error::new` is private to the core crate (`src/error.rs`). Neither a C caller
nor a C API unit test can construct such an error through a supported API.
The core's small-cap bisection unit test cannot pass its error to this crate.

The two production calls are `System::dew_point_from_pw` and
`System::t_wet_bulb_from_hum_ratio`. The first starts with the temperature
domain; the second uses the computed dew point and validated dry bulb.
SI bounds are -100 to 200; IP bounds are -148 to 392. Every successful probe
halves the bracket, and a failed probe returns its own error immediately.
A width of at most 540 needs fewer than 60 exact halvings to meet
`BRACKET_WIDTH = 1.0e-14`; floating-point rounding either continues shrinking
the interval or reaches the midpoint-adjacency stop, well before
`MAX_ITERATIONS = 200`. Neither the callback nor the cap is caller-controlled.
The f32 wrappers use the same f64 solvers.

`capi/tests/mutants_4_error_code.rs` adds SI and IP exported solver checks
around zero and at adjacent floating-point temperatures surrounding the triple
point. Each checks exact success code, decoded kind, NUL-terminated name and
output bits against the core. These tests support the reachability analysis;
they do not claim to kill the equivalent mutation. Existing
`capi/tests/mutants_1_error_code.rs` covers every numeric kind and name,
including kind 3 with packed input bits. This API has no error-detail structure,
text-copy buffer or exported callback. No production defect was found.

Validation with cargo-mutants 27.1.0: both requested offline sweeps tested
26 mutants, caught 25 and missed only the equivalent arm above, with no
timeouts or build failures. Both new tests passed in 0.00 seconds. Workspace
formatting and C API Clippy with warnings denied passed.
`cargo test --offline --workspace -j 4` also passed, including both new tests.
The full gate passed with exit code 0 and final line `GATE GREEN` when
`XDG_CACHE_HOME` and `GOLANGCI_LINT_CACHE` pointed into `target/gate/cache`.
The first gate attempt stopped at Go staticcheck because its default cache
was read-only; the successful rerun used the unchanged gate script.
