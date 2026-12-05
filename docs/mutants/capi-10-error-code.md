Mutants missed before this row: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:38:9`, `error_code` | Delete the `ErrorKind::NoConvergence` match arm | The only production source is `src/system.rs::bisect`, whose two callers supply 200 iterations for finite temperature brackets at most 540 degrees wide, so width or midpoint adjacency terminates the solve before exhaustion. |

Equivalence applies to the current exported API. The deletion would encode a
hypothetical `NoConvergence` error as kind 4 instead of kind 3. However,
`Error::new` is private to the core crate (`src/error.rs`), and the C API has no
caller-controlled iteration limit or callback that can produce this error.
A C API unit test cannot construct this error through the supported core API.

In `src/system.rs`, `dew_point_from_pw` bisects `[t_min, t_max]`:
SI -100 to 200 and IP -148 to 392. `t_wet_bulb_from_hum_ratio` bisects
`[dew, t_dry_bulb]`, inside those bounds after validation and dew-point capping.
Each probe either halves the bracket or propagates its own error immediately.
`BRACKET_WIDTH` is `1.0e-14`; fewer than 60 exact halvings reduce even the
widest bracket below that threshold. Floating-point midpoint rounding can
instead reach an endpoint, which also returns success. Neither route can
exhaust `MAX_ITERATIONS = 200`. The core's small-cap bisection unit test
exercises exhaustion, but that private helper is unavailable to the C API.

`capi/tests/mutants_10_error_code.rs` checks all kind names including their
terminating NUL and signed upper-bit masking, each reachable solver error
kind against the core (exact code, input and unchanged output bits), null
output handling, and inverse solves around zero and at the triple point in
both unit systems against the core output bits. These checks support the
reachable contract; they do not claim to kill the equivalent mutation.
There is no text-copy or error-detail API in this C wrapper.

Validation with cargo-mutants 27.1.0: both requested offline sweeps tested
26 mutants, caught 25, and missed only the equivalent arm listed above;
neither reported a timeout. `cargo test --offline --workspace -j 4` passed,
including the four new tests in 0.00 seconds. Focused clippy with warnings
as errors, `cargo fmt --all --check`, and the lint-standard checker passed.
Both `tools/gate.sh` attempts stopped at the prerequisite check because the
Rust target `aarch64-unknown-linux-gnu` is not installed; the full gate did
not run to `GATE GREEN`.
