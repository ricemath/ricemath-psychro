Mutants missed before this row: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:38:9`, `error_code` | Delete the `ErrorKind::NoConvergence` match arm | The only producer, `src/system.rs::bisect`, cannot exhaust the 200 iterations used by its two production callers because their finite temperature brackets reach the width or midpoint-adjacency success condition first. |

This is equivalence for the current exported API. Removing the arm would encode
a hypothetical `NoConvergence` as kind 4 instead of kind 3. The core's
`Error::new` constructor is crate-private, so a C API test cannot inject that
error through a supported constructor. No exported function accepts an iteration
cap or a solver callback. The core's small-cap bisection unit test can construct
this error internally but cannot return it to this wrapper.

The two production callers are `System::dew_point_from_pw`, which uses
`[t_min, t_max]`, and `System::t_wet_bulb_from_hum_ratio`, which uses
`[dew, t_dry_bulb]` after validating the dry bulb and capping its dew point.
SI temperatures range from -100 to 200; IP temperatures range from -148 to 392.
`MAX_ITERATIONS` is 200 and `BRACKET_WIDTH` is `1.0e-14`. Each successful
predicate probe halves the bracket; a failed probe returns its error immediately.
The widest initial bracket is 540 degrees, which needs fewer than 60 exact
halvings to reach the width threshold. Floating-point midpoint adjacency also
returns success. Thus the exhaustion branch cannot supply this error to
`error_code`, including through the f32 wrappers that widen inputs to f64.

Given adjacent representable temperatures below, at, and above each unit
system's triple point, when both exported f64 solvers run, then they return
success code 0, kind 0, the exact NUL-terminated name `ok`, and output bits equal
to the core results. These checks are in
`capi/tests/mutants_7_error_code.rs`, tests
`si_solvers_converge_around_triple_point` and
`ip_solvers_converge_around_triple_point`. They support the reachability analysis;
they do not kill the equivalent mutation. Existing C API tests cover every
documented kind name, packed input positions, invalid inputs and null outputs.

Validation: both requested offline cargo-mutants 27.1.0 sweeps tested 26 mutants,
caught 25, and missed only the equivalent deletion above, with no timeouts.
The two new tests passed in 0.00 seconds in the focused run.
`tools/gate.sh` exited 0 with final line `GATE GREEN` when cache directories
were set to writable paths under `target/` using `XDG_CACHE_HOME` and
`GOLANGCI_LINT_CACHE`; the initial attempt stopped at a read-only staticcheck
cache outside the checkout.
